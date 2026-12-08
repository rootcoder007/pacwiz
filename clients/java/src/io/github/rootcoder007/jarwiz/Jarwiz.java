package io.github.rootcoder007.jarwiz;

import java.io.BufferedReader;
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
 * Java client for the jarwiz program: starts {@code jarwiz serve} and talks MCP (JSON-RPC
 * over stdin/stdout). Java 11+, no dependencies.
 */
public final class Jarwiz implements AutoCloseable {

    /** Text a tool returned and whether it reported an error. */
    public static final class Result {
        public final String text;
        public final boolean isError;

        Result(String text, boolean isError) {
            this.text = text;
            this.isError = isError;
        }

        @Override
        public String toString() {
            return (isError ? "[error] " : "") + text;
        }
    }

    private final Process proc;
    private final Writer in;
    private final BufferedReader out;
    private int id;

    /** The jarwiz program to run: $JARWIZ_CORE, else "jarwiz" on PATH. */
    public static String bin() {
        String b = System.getenv("JARWIZ_CORE");
        return b == null || b.isEmpty() ? "jarwiz" : b;
    }

    /** Starts {@code jarwiz serve} and completes the MCP handshake. */
    public Jarwiz(boolean allowInstall) throws IOException {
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
        if (line == null) throw new IOException("jarwiz closed");
        Map<?, ?> r = (Map<?, ?>) Json.parse(line);
        if (r.get("error") != null) throw new IOException(String.valueOf(((Map<?, ?>) r.get("error")).get("message")));
        return r.get("result");
    }

    /** Names of the tools the server offers. */
    public List<String> tools() throws IOException {
        List<String> names = new ArrayList<>();
        for (Object t : (List<?>) ((Map<?, ?>) rpc("tools/list", Map.of())).get("tools")) {
            names.add((String) ((Map<?, ?>) t).get("name"));
        }
        return names;
    }

    /** Runs one tool. */
    public Result call(String tool, Map<String, ?> args) throws IOException {
        Map<?, ?> r = (Map<?, ?>) rpc("tools/call", Map.of("name", tool, "arguments", args));
        List<?> c = (List<?>) r.get("content");
        String text = c == null || c.isEmpty() ? "" : (String) ((Map<?, ?>) c.get(0)).get("text");
        return new Result(text, Boolean.TRUE.equals(r.get("isError")));
    }

    public Result run(String code) throws IOException { return call("run", Map.of("code", code)); }

    public Result find(String query) throws IOException { return call("find", Map.of("query", query)); }

    public Result help(String pkg, String topic) throws IOException { return call("help", Map.of("pkg", pkg, "topic", topic)); }

    /** Adds packages ("pkg" or "user/pkg") to the lab library; needs allowInstall. */
    public Result install(String... pkgs) throws IOException { return call("install", Map.of("pkgs", List.of(pkgs))); }

    @Override
    public void close() throws IOException {
        in.close();
        try {
            proc.waitFor();
        } catch (InterruptedException e) {
            Thread.currentThread().interrupt();
        }
    }

    /** Asks a model a question (model null lets jarwiz choose); returns the parsed JSON answer. */
    public static Map<?, ?> que(String question, String model, boolean allowInstall) throws IOException {
        List<String> cmd = new ArrayList<>(List.of(bin(), "que", "--json", "-q"));
        if (model != null) cmd.addAll(List.of("-m", model));
        if (allowInstall) cmd.add("--allow-install");
        cmd.add(question);
        Process p = new ProcessBuilder(cmd).redirectError(ProcessBuilder.Redirect.INHERIT).start();
        String s = new String(p.getInputStream().readAllBytes(), StandardCharsets.UTF_8);
        try {
            if (p.waitFor() != 0) throw new IOException("jarwiz que failed");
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
