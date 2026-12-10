// .NET client for the pacwiz program: starts `pacwiz serve` and talks MCP (JSON-RPC lines on
// stdin/stdout). No dependencies beyond the runtime.
//
//   using var p = new Pacwiz.Client();
//   Console.WriteLine(p.Run("summary(lm(mpg ~ wt, mtcars))").Text);
//   Console.WriteLine(Pacwiz.Client.Aye("Do lm() and glm() agree on mpg ~ wt?").Text);
using System.Diagnostics;
using System.Text;
using System.Text.Json;
using System.Text.Json.Nodes;

namespace Pacwiz;

/// <summary>What a tool returned: its text, and whether it reported a failure.</summary>
public sealed record Result(string Text, bool IsError);

/// <summary>A model's answer, from <see cref="Client.Aye"/>.</summary>
/// <param name="Text">The answer, in plain words.</param>
/// <param name="Model">The model that answered, as provider:model.</param>
/// <param name="Lab">The lab that keeps every step (pacwiz replay LAB runs it again).</param>
/// <param name="Steps">How many model turns it took.</param>
/// <param name="TokensIn">Tokens sent to the model, over all turns.</param>
/// <param name="TokensOut">Tokens the model wrote.</param>
/// <param name="CostUsd">The cost, when the provider reports it.</param>
/// <param name="Secs">Seconds from start to answer.</param>
/// <param name="Extra">Any other field pacwiz returned, as is.</param>
public sealed record Answer(string Text, string Model, string Lab, int Steps, long TokensIn, long TokensOut,
    double? CostUsd, double Secs, JsonObject Extra);

/// <summary>A running <c>pacwiz serve</c>, with a lab of its own. Calls from several threads are
/// serialised.</summary>
public sealed class Client : IDisposable
{
    readonly Process _p;
    readonly object _lock = new();
    int _id;

    /// <summary>The pacwiz program this client starts: PACWIZ_CORE when set, else pacwiz in an
    /// absolute PATH entry (never the current folder).</summary>
    /// <exception cref="InvalidOperationException">Neither is there.</exception>
    public static string BinPath
    {
        get
        {
            if (Environment.GetEnvironmentVariable("PACWIZ_CORE") is { Length: > 0 } p) return p;
            // Only absolute entries: Windows looks in the current folder before PATH, so a bare
            // "pacwiz" would run a pacwiz.exe left in whatever folder this runs from (CWE-427).
            var win = OperatingSystem.IsWindows();
            // On Windows only .exe and .com: a .cmd or .bat earlier on PATH would run through
            // cmd.exe, which reads the arguments as commands of its own.
            var exts = win ? new[] { ".exe", ".com" } : new[] { "" };
            const UnixFileMode x = UnixFileMode.UserExecute | UnixFileMode.GroupExecute | UnixFileMode.OtherExecute;
            var dirs = (Environment.GetEnvironmentVariable("PATH") ?? "").Split(Path.PathSeparator)
                .Where(Path.IsPathFullyQualified);
            // Path.Join, not Combine: Combine would drop the folder before a rooted name
            foreach (var f in dirs.SelectMany(d => exts.Select(e => Path.Join(d, "pacwiz" + e))))
            {
                if (File.Exists(f) && (win || (File.GetUnixFileMode(f) & x) != 0)) return f;
            }
            throw new InvalidOperationException("pacwiz is not on PATH; install it or set PACWIZ_CORE");
        }
    }

    /// <summary>Start <c>pacwiz serve</c> and open its MCP session.</summary>
    /// <param name="allowInstall">Let <see cref="Install"/> add packages to the lab's own library.</param>
    /// <exception cref="InvalidOperationException">The program could not be started; see <see cref="BinPath"/>.</exception>
    public Client(bool allowInstall = false)
    {
        var psi = new ProcessStartInfo(BinPath)
        {
            RedirectStandardInput = true,
            RedirectStandardOutput = true,
            UseShellExecute = false,
            StandardInputEncoding = new UTF8Encoding(false),
            StandardOutputEncoding = Encoding.UTF8,
        };
        psi.ArgumentList.Add("serve");
        if (allowInstall) psi.ArgumentList.Add("--allow-install");
        try
        {
            _p = Process.Start(psi) ?? throw new InvalidOperationException($"cannot start {BinPath}");
        }
        catch (System.ComponentModel.Win32Exception e)
        {
            throw new InvalidOperationException($"cannot start {BinPath}: {e.Message}", e);
        }
        Rpc("initialize", new JsonObject { ["protocolVersion"] = "2025-06-18" });
    }

    JsonNode? Rpc(string method, JsonObject prms)
    {
        string? line;
        lock (_lock)
        {
            var req = new JsonObject { ["jsonrpc"] = "2.0", ["id"] = ++_id, ["method"] = method, ["params"] = prms };
            _p.StandardInput.Write(req.ToJsonString() + "\n");
            _p.StandardInput.Flush();
            line = _p.StandardOutput.ReadLine();
        }
        if (line is null) throw new InvalidOperationException("pacwiz closed");
        var r = JsonNode.Parse(line)!.AsObject();
        if (r["error"] is JsonObject err) throw new InvalidOperationException(err["message"]?.GetValue<string>() ?? "error");
        return r["result"];
    }

    /// <summary>The names of the tools this pacwiz offers, such as run, find, help.</summary>
    public IReadOnlyList<string> Tools() =>
        Rpc("tools/list", new JsonObject())!["tools"]!.AsArray().Select(t => t!["name"]!.GetValue<string>()).ToList();

    /// <summary>Call any tool by name, with its arguments as its schema gives them.</summary>
    public Result Call(string tool, JsonObject args)
    {
        var r = Rpc("tools/call", new JsonObject { ["name"] = tool, ["arguments"] = args })!;
        var text = r["content"]?.AsArray().FirstOrDefault()?["text"]?.GetValue<string>() ?? "";
        return new Result(text, r["isError"]?.GetValue<bool>() ?? false);
    }

    /// <summary>Run R code in a new R process inside the lab. An R error does not throw: it comes
    /// back with IsError set.</summary>
    public Result Run(string code) => Call("run", new JsonObject { ["code"] = code });

    /// <summary>Search CRAN, r-universe and GitHub for R packages.</summary>
    public Result Find(string query) => Call("find", new JsonObject { ["query"] = query });

    /// <summary>Read a package's help: its index, or one topic.</summary>
    public Result Help(string pkg, string topic = "") => Call("help", new JsonObject { ["pkg"] = pkg, ["topic"] = topic });

    /// <summary>Install packages into the lab's own library; refused, with IsError set, unless the
    /// client was made with allowInstall.</summary>
    public Result Install(params string[] pkgs) =>
        Call("install", new JsonObject { ["pkgs"] = new JsonArray(pkgs.Select(p => (JsonNode)p!).ToArray()) });

    /// <summary>Stop the pacwiz process and wait for it. The lab is kept.</summary>
    public void Dispose()
    {
        try
        {
            _p.StandardInput.Close();
        }
        catch (IOException e)
        {
            // the process had already exited and closed its end: nothing left to close
            Trace.TraceInformation($"pacwiz: input already closed ({e.Message})");
        }
        _p.WaitForExit();
        _p.Dispose();
    }

    /// <summary>Ask a model a research question; it answers by running code, in a new lab, in the
    /// sandbox. model: "provider:model" (such as "ollama:qwen3.5:4b"), or null for pacwiz's choice.</summary>
    public static Answer Aye(string question, string? model = null, bool allowInstall = false)
    {
        var psi = new ProcessStartInfo(BinPath)
        {
            RedirectStandardOutput = true,
            RedirectStandardError = true,
            UseShellExecute = false,
            StandardOutputEncoding = Encoding.UTF8,
        };
        foreach (var a in new[] { "aye", "--json", "-q" }) psi.ArgumentList.Add(a);
        if (model is not null) { psi.ArgumentList.Add("-m"); psi.ArgumentList.Add(model); }
        if (allowInstall) psi.ArgumentList.Add("--allow-install");
        // "--": a question that starts with "-" is the question, not an option
        psi.ArgumentList.Add("--");
        psi.ArgumentList.Add(question);
        using var p = Process.Start(psi)!;
        var err = p.StandardError.ReadToEndAsync();
        var outText = p.StandardOutput.ReadToEnd();
        p.WaitForExit();
        if (p.ExitCode != 0) throw new InvalidOperationException($"pacwiz aye failed: {err.Result.Trim()}");
        var d = JsonNode.Parse(outText)!.AsObject();
        JsonNode? Take(string k) { var v = d[k]; d.Remove(k); return v; }
        return new Answer(
            Take("answer")?.GetValue<string>() ?? "",
            Take("model")?.GetValue<string>() ?? "",
            Take("lab")?.GetValue<string>() ?? "",
            Take("steps")?.GetValue<int>() ?? 0,
            Take("tokens_in")?.GetValue<long>() ?? 0,
            Take("tokens_out")?.GetValue<long>() ?? 0,
            Take("cost_usd")?.GetValue<double?>(),
            Take("secs")?.GetValue<double>() ?? 0,
            d);
    }
}
