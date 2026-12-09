// Conformance checks shared by every client, plus JSON edge cases. Exits 1 on failure.
#include "pacwiz.hpp"

#include <cstdio>
#include <cstdlib>

static int fails = 0;
static void check(bool ok, const std::string& what) {
    std::printf("%s %s\n", ok ? "ok  " : "FAIL", what.c_str());
    if (!ok) ++fails;
}

int main() {
    using namespace pacwiz;
    // JSON
    Value v = parse(R"({"a":[1,2.5,-3e2],"s":"\u00e9\ud83d\ude00\n\"","t":true,"n":null,"o":{}})");
    check(v["a"].arr().size() == 3 && v["a"].arr()[2].num() == -300, "json numbers");
    check(v["s"].str() == "é😀\n\"", "json unicode + surrogates");
    check(v["t"].boolean() && v["n"].is_null() && v["missing"].is_null(), "json literals");
    check(dump(parse(dump(v))) == dump(v), "json round trip");
    check(parse("\"\\ud800x\"").str() == "\xEF\xBF\xBDx", "lone surrogate -> U+FFFD");
    check(dump(Value(1e308 * 10)) == "null", "non-finite written as null");
    check(parse("-0.5e-3").num() == -0.0005 && parse("0").num() == 0, "valid numbers");
    for (const char* bad : {"", "{", "[1,", "\"abc", "{\"a\" 1}", "tru", "[1]x", "\"\\u12\"", "-e4", "2.5-3", "e23", "01", "1.", ".5", "-", "1e", "1e999", "\"a\tb\"", "\"\\x\""}) {
        bool threw = false;
        try { parse(bad); } catch (const std::runtime_error&) { threw = true; }
        check(threw, std::string("json rejects ") + bad);
    }
    std::string deep(1000, '[');
    bool threw = false;
    try { parse(deep); } catch (const std::runtime_error&) { threw = true; }
    check(threw, "json depth limit");

    // conformance against the real program
    {
        Client c;
        auto t = c.tools();
        check(t == std::vector<std::string>{"find", "help", "run", "names", "db", "licenses", "vulns", "skill", "updates", "repos", "remember", "permission"}, "tools");
        Result r = c.run("cat(6 * 7)");
        check(!r.is_error && r.text == "42", "run -> 42: " + r.text);
        r = c.run("stop('boom')");
        check(r.is_error && r.text.find("boom") != std::string::npos, "error run");
        check(c.install({"x"}).is_error, "install refused without allow_install");
        r = c.run("cat('é ✓ \"q\" \\\\ \\n')");
        check(r.text == "é ✓ \"q\" \\", "unicode and escapes: " + r.text);
    }
    if (std::getenv("PACWIZ_MOCK")) {
        Value a = aye("x", "mock");
        check(a["answer"].str() == "done" && a["steps"].num() == 2, "aye mock");
    }
    return fails ? 1 : 0;
}
