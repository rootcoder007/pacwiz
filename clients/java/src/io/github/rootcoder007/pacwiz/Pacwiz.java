package io.github.rootcoder007.pacwiz;

import java.io.BufferedReader;
import java.io.File;
import java.io.FileNotFoundException;
import java.io.IOException;
import java.io.InputStreamReader;
import java.io.OutputStreamWriter;
import java.io.Writer;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;

/**
 * A running {@code pacwiz serve}, with a lab of its own.
 *
 * <p>Every call runs in that lab, so packages added with {@link #install} are there for later
 * {@link #run} calls. Calls from several threads are serialised. Use it in a
 * try-with-resources block, or call {@link #close}.
 *
 * <pre>{@code
 * try (Pacwiz p = new Pacwiz(false)) {
 *     System.out.println(p.run("print(6 * 7)").text);   // [1] 42
 * }
 * }</pre>
 */
public final class Pacwiz implements AutoCloseable {

    /** What a tool returned. */
    public static final class Result {
        /**
         * The tool's output: for {@link Pacwiz#run}, what the R code printed, then its messages,
         * warnings and errors.
         */
        public final String text;
        /** True when the tool reported a failure, such as an R error or a refused install. */
        public final boolean isError;

        Result(String text, boolean isError) {
            this.text = text;
            this.isError = isError;
        }

        /** The text, after {@code [error] } when the tool reported a failure. */
        @Override
        public String toString() {
            return (isError ? "[error] " : "") + text;
        }
    }

    private final Process proc;
    private final Writer in;
    private final BufferedReader out;
    private int id;

    /**
     * The pacwiz program this client starts.
     *
     * @return the environment variable {@code PACWIZ_CORE} when it is set, else {@code pacwiz}
     *     in an absolute {@code PATH} entry (never the current folder)
     * @throws FileNotFoundException when neither is there
     */
    public static String bin() throws FileNotFoundException {
        String b = System.getenv("PACWIZ_CORE");
        if (b != null && !b.isEmpty()) return b;
        // Only absolute entries: Windows looks in the current folder before PATH, so a bare
        // "pacwiz" would run a pacwiz.exe left in whatever folder this runs from (CWE-427).
        boolean win = System.getProperty("os.name", "").startsWith("Windows");
        // On Windows only .exe and .com: a .cmd or .bat earlier on PATH would run through
        // cmd.exe, which reads the arguments as commands of its own.
        String[] exts = win ? new String[] {".exe", ".com"} : new String[] {""};
        String path = System.getenv("PATH");
        for (String d : (path == null ? "" : path).split(File.pathSeparator)) {
            if (d.isEmpty() || !new File(d).isAbsolute()) continue;
            for (String e : exts) {
                File f = new File(d, "pacwiz" + e);
                if (f.isFile() && f.canExecute()) return f.getPath();
            }
        }
        throw new FileNotFoundException("pacwiz is not on PATH; install it or set PACWIZ_CORE");
    }

    /**
     * Starts {@code pacwiz serve} and completes the MCP handshake.
     *
     * @param allowInstall let {@link #install} add packages to the lab's own library; your own
     *     libraries are never changed
     * @throws IOException when the program cannot be started (see {@link #bin}) or closes
     */
    public Pacwiz(boolean allowInstall) throws IOException {
        List<String> cmd = new ArrayList<>(List.of(bin(), "serve"));
        if (allowInstall) cmd.add("--allow-install");
        proc = new ProcessBuilder(cmd).redirectError(ProcessBuilder.Redirect.INHERIT).start();
        in = new OutputStreamWriter(proc.getOutputStream(), StandardCharsets.UTF_8);
        out = new BufferedReader(new InputStreamReader(proc.getInputStream(), StandardCharsets.UTF_8));
        rpc("initialize", Map.of("protocolVersion", "2025-06-18"));
    }

    private synchronized Object rpc(String method, Map<String, ?> params) throws IOException {
        Map<String, Object> req = new LinkedHashMap<>();
        req.put("jsonrpc", "2.0");
        req.put("id", ++id);
        req.put("method", method);
        req.put("params", params);
        in.write(Json.write(req) + "\n");
        in.flush();
        String line = out.readLine();
        if (line == null) throw new IOException("pacwiz closed");
        Map<?, ?> r = (Map<?, ?>) Json.parse(line);
        if (r.get("error") != null) throw new IOException(String.valueOf(((Map<?, ?>) r.get("error")).get("message")));
        return r.get("result");
    }

    /**
     * The tools this pacwiz offers.
     *
     * @return their names, such as {@code run}, {@code find} and {@code help}
     * @throws IOException when pacwiz has closed
     */
    public List<String> tools() throws IOException {
        List<String> names = new ArrayList<>();
        for (Object t : (List<?>) ((Map<?, ?>) rpc("tools/list", Map.of())).get("tools")) {
            names.add((String) ((Map<?, ?>) t).get("name"));
        }
        return names;
    }

    /**
     * Calls any tool by name.
     *
     * @param tool a name from {@link #tools}
     * @param args the tool's arguments, as its schema gives them
     * @return the tool's text; a failure inside the tool is a result with {@code isError} set
     * @throws IOException when pacwiz refuses the call (an unknown tool, for one) or has closed
     */
    public Result call(String tool, Map<String, ?> args) throws IOException {
        Map<?, ?> r = (Map<?, ?>) rpc("tools/call", Map.of("name", tool, "arguments", args));
        List<?> c = (List<?>) r.get("content");
        String text = c == null || c.isEmpty() ? "" : (String) ((Map<?, ?>) c.get(0)).get("text");
        return new Result(text, Boolean.TRUE.equals(r.get("isError")));
    }

    /**
     * Runs R code in a new R process inside the lab ({@code --vanilla}, the lab's library
     * first). An R error is not an exception: it comes back with {@code isError} set.
     *
     * @param code R code, one or more lines
     * @return what the code printed, then its messages, warnings and errors
     * @throws IOException when pacwiz has closed
     */
    public Result run(String code) throws IOException { return call("run", Map.of("code", code)); }

    /**
     * Searches CRAN, r-universe and GitHub for R packages.
     *
     * @param query words to search for, such as {@code "negative binomial mixed model"}
     * @return the packages found
     * @throws IOException when pacwiz has closed
     */
    public Result find(String query) throws IOException { return call("find", Map.of("query", query)); }

    /**
     * Reads a package's help.
     *
     * @param pkg the package name
     * @param topic a help topic, such as a function name; {@code ""} for the package's index
     * @return the help text
     * @throws IOException when pacwiz has closed
     */
    public Result help(String pkg, String topic) throws IOException { return call("help", Map.of("pkg", pkg, "topic", topic)); }

    /**
     * Installs packages into the lab's own library. Refused, with {@code isError} set, unless
     * this instance was started with {@code allowInstall}.
     *
     * @param pkgs {@code "pkg"} (CRAN), {@code "user/pkg"} (r-universe) or
     *     {@code "github:owner/repo"}
     * @return the install log
     * @throws IOException when pacwiz has closed
     */
    public Result install(String... pkgs) throws IOException { return call("install", Map.of("pkgs", List.of(pkgs))); }

    /**
     * Stops the pacwiz process and waits for it to exit. The lab is kept.
     *
     * @throws IOException when its input cannot be closed
     */
    @Override
    public void close() throws IOException {
        in.close();
        try {
            proc.waitFor();
        } catch (InterruptedException e) {
            Thread.currentThread().interrupt();
        }
    }

    /**
     * Asks a model a research question; it answers by running code.
     *
     * <p>Runs {@code pacwiz aye --json}: the model writes and runs code in a new lab, in the
     * operating system's sandbox, and every step is kept there.
     *
     * @param question the question, in plain words
     * @param model {@code provider:model}, such as {@code "ollama:qwen3.5:4b"},
     *     {@code "anthropic"}, {@code "openai:gpt-5"}, {@code "gemini"}, {@code "deepseek"},
     *     {@code "openrouter"} or {@code "claude"}; {@code null} lets pacwiz choose (its
     *     {@code model} setting, else the first API key in the environment, Claude Code, then a
     *     local Ollama model)
     * @param allowInstall let the model install packages into the lab's own library
     * @return the answer as a map: {@code answer}, {@code model}, {@code lab}, {@code steps},
     *     {@code tokens_in}, {@code tokens_out}, {@code cost_usd} and {@code secs}
     * @throws IOException when pacwiz fails, for example with no model available
     */
    public static Map<?, ?> aye(String question, String model, boolean allowInstall) throws IOException {
        List<String> cmd = new ArrayList<>(List.of(bin(), "aye", "--json", "-q"));
        if (model != null) cmd.addAll(List.of("-m", model));
        if (allowInstall) cmd.add("--allow-install");
        // "--": a question that starts with "-" is the question, not an option
        cmd.add("--");
        cmd.add(question);
        Process p = new ProcessBuilder(cmd).redirectError(ProcessBuilder.Redirect.INHERIT).start();
        String s = new String(p.getInputStream().readAllBytes(), StandardCharsets.UTF_8);
        try {
            if (p.waitFor() != 0) throw new IOException("pacwiz aye failed");
        } catch (InterruptedException e) {
            Thread.currentThread().interrupt();
            throw new IOException(e);
        }
        return (Map<?, ?>) Json.parse(s.trim());
    }

    /** Minimal JSON reader and writer: maps, lists, strings, numbers, booleans, null. */
    static final class Json {
        private final String s;
        private int i;

        private Json(String s) { this.s = s; }

        static Object parse(String s) {
            Json j = new Json(s);
            Object v = j.value();
            j.ws();
            if (j.i != s.length()) throw new IllegalArgumentException("trailing JSON at " + j.i);
            return v;
        }

        private void ws() { while (i < s.length() && Character.isWhitespace(s.charAt(i))) i++; }

        private Object value() {
            ws();
            char c = s.charAt(i);
            if (c == '{') {
                Map<String, Object> m = new LinkedHashMap<>();
                i++;
                ws();
                if (s.charAt(i) == '}') { i++; return m; }
                while (true) {
                    ws();
                    String k = str();
                    ws();
                    if (s.charAt(i++) != ':') throw new IllegalArgumentException("expected : at " + i);
                    m.put(k, value());
                    ws();
                    char d = s.charAt(i++);
                    if (d == '}') return m;
                    if (d != ',') throw new IllegalArgumentException("expected , at " + i);
                }
            }
            if (c == '[') {
                List<Object> a = new ArrayList<>();
                i++;
                ws();
                if (s.charAt(i) == ']') { i++; return a; }
                while (true) {
                    a.add(value());
                    ws();
                    char d = s.charAt(i++);
                    if (d == ']') return a;
                    if (d != ',') throw new IllegalArgumentException("expected , at " + i);
                }
            }
            if (c == '"') return str();
            if (s.startsWith("true", i)) { i += 4; return Boolean.TRUE; }
            if (s.startsWith("false", i)) { i += 5; return Boolean.FALSE; }
            if (s.startsWith("null", i)) { i += 4; return null; }
            int st = i;
            while (i < s.length() && "+-0123456789.eE".indexOf(s.charAt(i)) >= 0) i++;
            if (st == i) throw new IllegalArgumentException("bad JSON at " + i);
            return Double.parseDouble(s.substring(st, i));
        }

        private String str() {
            if (s.charAt(i++) != '"') throw new IllegalArgumentException("expected string at " + i);
            StringBuilder b = new StringBuilder();
            while (true) {
                char c = s.charAt(i++);
                if (c == '"') return b.toString();
                if (c != '\\') { b.append(c); continue; }
                char e = s.charAt(i++);
                switch (e) {
                    case 'n': b.append('\n'); break;
                    case 't': b.append('\t'); break;
                    case 'r': b.append('\r'); break;
                    case 'b': b.append('\b'); break;
                    case 'f': b.append('\f'); break;
                    case 'u': b.append((char) Integer.parseInt(s.substring(i, i + 4), 16)); i += 4; break;
                    default: b.append(e);
                }
            }
        }

        static String write(Object v) {
            if (v == null) return "null";
            if (v instanceof String) return quote((String) v);
            if (v instanceof Boolean || v instanceof Integer || v instanceof Long) return v.toString();
            if (v instanceof Number) return Double.toString(((Number) v).doubleValue());
            if (v instanceof Map) {
                StringBuilder b = new StringBuilder("{");
                for (Map.Entry<?, ?> e : ((Map<?, ?>) v).entrySet()) {
                    if (b.length() > 1) b.append(',');
                    b.append(quote(String.valueOf(e.getKey()))).append(':').append(write(e.getValue()));
                }
                return b.append('}').toString();
            }
            if (v instanceof List) {
                StringBuilder b = new StringBuilder("[");
                for (Object o : (List<?>) v) {
                    if (b.length() > 1) b.append(',');
                    b.append(write(o));
                }
                return b.append(']').toString();
            }
            throw new IllegalArgumentException("cannot write " + v.getClass());
        }

        private static String quote(String s) {
            StringBuilder b = new StringBuilder("\"");
            for (char c : s.toCharArray()) {
                if (c == '"' || c == '\\') b.append('\\').append(c);
                else if (c == '\n') b.append("\\n");
                else if (c == '\r') b.append("\\r");
                else if (c == '\t') b.append("\\t");
                else if (c < 0x20) b.append(String.format("\\u%04x", (int) c));
                else b.append(c);
            }
            return b.append('"').toString();
        }
    }
}
