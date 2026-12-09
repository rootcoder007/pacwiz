// Conformance checks shared by every client. Run: dotnet run --project Pacwiz.Conformance
using System.Text.Json.Nodes;

var fails = 0;
void Check(bool ok, string what)
{
    if (!ok) { fails++; Console.Error.WriteLine("FAIL " + what); }
}

var home = Directory.CreateTempSubdirectory("pacwiz-dotnet").FullName;
Environment.SetEnvironmentVariable("PACWIZ_HOME", home);
try
{
    using (var j = new Pacwiz.Client())
    {
        var tools = string.Join(",", j.Tools());
        Check(tools == "find,help,run,names,db,licenses,vulns,skill,updates,repos,remember,permission", "tools " + tools);
        var r = j.Run("cat(6 * 7)");
        Check(r.Text == "42" && !r.IsError, "run 42: " + r);
        var e = j.Run("stop('boom')");
        Check(e.IsError && e.Text.Contains("boom"), "R error: " + e);
        Check(j.Install("x").IsError, "install refused without allowInstall");
        var u = j.Run("cat('é ✓ \"q\" \\\\ \\n')").Text;
        Check(u == "é ✓ \"q\" \\", "unicode round trip: " + u);
    }
    var mock = Path.Join(home, "mock.json");
    File.WriteAllText(mock, new JsonArray(
        new JsonObject { ["calls"] = new JsonArray(new JsonObject { ["name"] = "run", ["args"] = new JsonObject { ["code"] = "cat(1)" } }) },
        new JsonObject { ["text"] = "done" }).ToJsonString());
    Environment.SetEnvironmentVariable("PACWIZ_MOCK", mock);
    var a = Pacwiz.Client.Aye("x", "mock");
    Check(a.Text == "done" && a.Steps == 2, $"aye mock: {a.Text} {a.Steps}");
}
finally
{
    Directory.Delete(home, true);
}
Console.WriteLine(fails == 0 ? "conformance: all passed" : $"conformance: {fails} failed");
return fails == 0 ? 0 : 1;
