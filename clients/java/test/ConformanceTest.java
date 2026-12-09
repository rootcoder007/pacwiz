import io.github.rootcoder007.pacwiz.Pacwiz;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.List;
import java.util.Map;

/** Conformance checks shared by every client. Exits 1 on the first failure. */
public class ConformanceTest {
    static void check(boolean ok, String what) {
        if (!ok) {
            System.err.println("FAIL: " + what);
            System.exit(1);
        }
        System.out.println("ok   " + what);
    }

    public static void main(String[] a) throws Exception {
        try (Pacwiz j = new Pacwiz(false)) {
            check(j.tools().equals(List.of("find", "help", "run", "names", "db", "licenses", "vulns", "skill", "updates", "repos", "remember", "permission")), "tools " + j.tools());
            Pacwiz.Result r = j.run("cat(6 * 7)");
            check(!r.isError && r.text.equals("42"), "run -> 42: " + r);
            r = j.run("stop('boom')");
            check(r.isError && r.text.contains("boom"), "error run");
            check(j.install("x").isError, "install refused without allowInstall");
            r = j.run("cat('é ✓ \"q\" \\\\ \\n')");
            check(r.text.equals("é ✓ \"q\" \\"), "unicode and escapes: " + r.text);
        }
        // aye with the scripted model; PACWIZ_MOCK must point at a script (set by the caller)
        if (System.getenv("PACWIZ_MOCK") != null) {
            Map<?, ?> ans = Pacwiz.aye("x", "mock", false);
            check("done".equals(ans.get("answer")) && ((Double) ans.get("steps")) == 2.0, "aye mock " + ans);
        }
    }
}
