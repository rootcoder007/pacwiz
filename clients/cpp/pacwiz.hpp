/// @file pacwiz.hpp
/// @brief C++ client for the pacwiz program, in one header.
///
/// C++17 or later (also C++20, C++23), the standard library plus the OS process API. Starts
/// `pacwiz serve` and talks MCP (JSON-RPC lines). Licence: Apache-2.0 OR BSD-3-Clause OR MIT.
#ifndef PACWIZ_HPP
#define PACWIZ_HPP

#include <cmath>
#include <cstdint>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <stdexcept>
#include <string>
#include <utility>
#include <variant>
#include <vector>

#ifdef _WIN32
#ifndef NOMINMAX
#define NOMINMAX
#endif
#include <windows.h>
#else
#include <sys/socket.h>
#include <sys/stat.h>
#include <sys/types.h>
#include <sys/wait.h>
#include <unistd.h>
#endif

/// The pacwiz client: Client, aye(), and the small JSON Value they use.
namespace pacwiz {

// ---------------------------------------------------------------- JSON
struct Value;
/// A JSON array.
using Array = std::vector<Value>;
/// A JSON object, as name-value pairs in their order (lookups are linear: objects are small).
using Object = std::vector<std::pair<std::string, Value>>;

/// A JSON value: null, a boolean, a number, a string, an Array or an Object.
///
/// The accessors (str(), num(), arr(), obj()) throw `std::bad_variant_access` when the value
/// holds another type; operator[] never throws.
struct Value {
    /// The value itself.
    std::variant<std::nullptr_t, bool, double, std::string, Array, Object> v{nullptr};
    // A Value is made implicitly from any of these, so Object{{"code", "print(1)"}} builds a JSON object.
    /// JSON null.
    Value() = default;
    /// JSON null.
    Value(std::nullptr_t) {}
    /// A boolean. @param b the boolean
    Value(bool b) : v(b) {}
    /// A number (JSON numbers are doubles). @param n the number
    Value(int n) : v(static_cast<double>(n)) {}
    /// A number. @param d the number
    Value(double d) : v(d) {}
    /// A string, from a C string. @param s the string
    Value(const char* s) : v(std::string(s)) {}
    /// A string. @param s the string
    Value(std::string s) : v(std::move(s)) {}
    /// An array. @param a the array
    Value(Array a) : v(std::move(a)) {}
    /// An object. @param o the object
    Value(Object o) : v(std::move(o)) {}

    /// @return true for JSON null (also what operator[] gives for a missing member)
    bool is_null() const { return std::holds_alternative<std::nullptr_t>(v); }
    /// @return the string; throws when the value is not a string
    const std::string& str() const { return std::get<std::string>(v); }
    /// @return the number; throws when the value is not a number
    double num() const { return std::get<double>(v); }
    /// @return true only for JSON true; false for anything else
    bool boolean() const { return std::holds_alternative<bool>(v) && std::get<bool>(v); }
    /// @return the array; throws when the value is not an array
    const Array& arr() const { return std::get<Array>(v); }
    /// @return the object; throws when the value is not an object
    const Object& obj() const { return std::get<Object>(v); }
    /// An object's member.
    /// @param k the member's name
    /// @return the member, or null when it is missing or the value is not an object
    const Value& operator[](const std::string& k) const {
        static const Value none;
        if (auto o = std::get_if<Object>(&v))
            for (auto& [key, val] : *o)
                if (key == k) return val;
        return none;
    }
};

namespace detail {
inline void put_utf8(std::string& o, std::uint32_t c) {
    if (c < 0x80) o += static_cast<char>(c);
    else if (c < 0x800) { o += static_cast<char>(0xC0 | (c >> 6)); o += static_cast<char>(0x80 | (c & 0x3F)); }
    else if (c < 0x10000) { o += static_cast<char>(0xE0 | (c >> 12)); o += static_cast<char>(0x80 | ((c >> 6) & 0x3F)); o += static_cast<char>(0x80 | (c & 0x3F)); }
    else { o += static_cast<char>(0xF0 | (c >> 18)); o += static_cast<char>(0x80 | ((c >> 12) & 0x3F)); o += static_cast<char>(0x80 | ((c >> 6) & 0x3F)); o += static_cast<char>(0x80 | (c & 0x3F)); }
}

struct Parser {
    const std::string& s;
    std::size_t i = 0;
    int depth = 0;
    [[noreturn]] void fail(const char* m) const { throw std::runtime_error(std::string("JSON: ") + m + " at " + std::to_string(i)); }
    char peek() { ws(); if (i >= s.size()) fail("unexpected end"); return s[i]; }
    void ws() { while (i < s.size() && (s[i] == ' ' || s[i] == '\n' || s[i] == '\r' || s[i] == '\t')) ++i; }
    void expect(char c) { if (peek() != c) fail("unexpected character"); ++i; }
    std::uint32_t hex4() {
        if (i + 4 > s.size()) fail("short \\u escape");
        std::uint32_t c = 0;
        for (int k = 0; k < 4; ++k) {
            char h = s[i++];
            c <<= 4;
            if (h >= '0' && h <= '9') c |= static_cast<std::uint32_t>(h - '0');
            else if (h >= 'a' && h <= 'f') c |= static_cast<std::uint32_t>(h - 'a' + 10);
            else if (h >= 'A' && h <= 'F') c |= static_cast<std::uint32_t>(h - 'A' + 10);
            else fail("bad \\u escape");
        }
        return c;
    }
    std::string str() {
        expect('"');
        std::string o;
        while (true) {
            if (i >= s.size()) fail("unterminated string");
            char c = s[i++];
            if (c == '"') return o;
            if (static_cast<unsigned char>(c) < 0x20) fail("control character in string");
            if (c != '\\') { o += c; continue; }
            if (i >= s.size()) fail("unterminated escape");
            char e = s[i++];
            switch (e) {
                case 'n': o += '\n'; break;
                case 't': o += '\t'; break;
                case 'r': o += '\r'; break;
                case 'b': o += '\b'; break;
                case 'f': o += '\f'; break;
                case 'u': {
                    std::uint32_t c1 = hex4();
                    if (c1 >= 0xD800 && c1 < 0xDC00 && i + 1 < s.size() && s[i] == '\\' && s[i + 1] == 'u') {
                        std::size_t back = i;
                        i += 2;
                        std::uint32_t c2 = hex4();
                        if (c2 >= 0xDC00 && c2 < 0xE000) c1 = 0x10000 + ((c1 - 0xD800) << 10) + (c2 - 0xDC00);
                        else { c1 = 0xFFFD; i = back; }
                    } else if (c1 >= 0xD800 && c1 < 0xE000) {
                        c1 = 0xFFFD;  // lone surrogate
                    }
                    put_utf8(o, c1);
                    break;
                }
                case '"': case '\\': case '/': o += e; break;
                default: fail("bad escape");
            }
        }
    }
    // RFC 8259 number: -? (0 | [1-9][0-9]*) (. [0-9]+)? ([eE] [+-]? [0-9]+)?
    double number() {
        std::size_t st = i;
        auto digits = [&] { std::size_t d = i; while (i < s.size() && s[i] >= '0' && s[i] <= '9') ++i; return i > d; };
        if (i < s.size() && s[i] == '-') ++i;
        if (i < s.size() && s[i] == '0') ++i;
        else if (!digits()) fail("bad value");
        if (i < s.size() && s[i] == '.') { ++i; if (!digits()) fail("digits expected after ."); }
        if (i < s.size() && (s[i] == 'e' || s[i] == 'E')) {
            ++i;
            if (i < s.size() && (s[i] == '+' || s[i] == '-')) ++i;
            if (!digits()) fail("digits expected in exponent");
        }
        double d = std::strtod(s.substr(st, i - st).c_str(), nullptr);
        if (!std::isfinite(d)) fail("number out of range");
        return d;
    }
    Value val() {
        if (++depth > 256) fail("nested too deeply");
        Value r;
        char c = peek();
        if (c == '{') {
            ++i;
            Object o;
            if (peek() == '}') ++i;
            else
                while (true) {
                    std::string k = str();
                    expect(':');
                    o.emplace_back(std::move(k), val());
                    char d = peek();
                    ++i;
                    if (d == '}') break;
                    if (d != ',') fail("expected , or }");
                }
            r = Value(std::move(o));
        } else if (c == '[') {
            ++i;
            Array a;
            if (peek() == ']') ++i;
            else
                while (true) {
                    a.push_back(val());
                    char d = peek();
                    ++i;
                    if (d == ']') break;
                    if (d != ',') fail("expected , or ]");
                }
            r = Value(std::move(a));
        } else if (c == '"') r = Value(str());
        else if (s.compare(i, 4, "true") == 0) { i += 4; r = Value(true); }
        else if (s.compare(i, 5, "false") == 0) { i += 5; r = Value(false); }
        else if (s.compare(i, 4, "null") == 0) { i += 4; }
        else r = Value(number());
        --depth;
        return r;
    }
};

inline void quote(std::string& o, const std::string& s) {
    o += '"';
    for (char ch : s) {
        const auto c = static_cast<unsigned char>(ch);
        if (c == '"' || c == '\\') { o += '\\'; o += static_cast<char>(c); }
        else if (c == '\n') o += "\\n";
        else if (c == '\r') o += "\\r";
        else if (c == '\t') o += "\\t";
        else if (c < 0x20) { char b[8]; std::snprintf(b, sizeof b, "\\u%04x", c); o += b; }
        else o += static_cast<char>(c);
    }
    o += '"';
}
}  // namespace detail

/// Parses JSON text (RFC 8259).
/// @param s the text
/// @return the value
/// @throws std::runtime_error on text that is not one complete JSON value
inline Value parse(const std::string& s) {
    detail::Parser p{s};
    Value v = p.val();
    p.ws();
    if (p.i != s.size()) p.fail("trailing characters");
    return v;
}

/// Appends a value as compact JSON. Numbers that are not finite are written as null.
/// @param o the string to append to
/// @param x the value
inline void write(std::string& o, const Value& x) {
    if (x.is_null()) o += "null";
    else if (auto b = std::get_if<bool>(&x.v)) o += *b ? "true" : "false";
    else if (auto d = std::get_if<double>(&x.v)) {
        if (!std::isfinite(*d)) { o += "null"; return; }
        char buf[32];
        std::snprintf(buf, sizeof buf, "%.17g", *d);
        o += buf;
    } else if (auto s = std::get_if<std::string>(&x.v)) detail::quote(o, *s);
    else if (auto a = std::get_if<Array>(&x.v)) {
        o += '[';
        for (std::size_t k = 0; k < a->size(); ++k) { if (k) o += ','; write(o, (*a)[k]); }
        o += ']';
    } else {
        const Object& ob = std::get<Object>(x.v);
        o += '{';
        for (std::size_t k = 0; k < ob.size(); ++k) {
            if (k) o += ',';
            detail::quote(o, ob[k].first);
            o += ':';
            write(o, ob[k].second);
        }
        o += '}';
    }
}

/// A value as compact JSON text.
/// @param x the value
/// @return the text
inline std::string dump(const Value& x) {
    std::string o;
    write(o, x);
    return o;
}

// ---------------------------------------------------------------- process
#ifdef _WIN32
namespace detail {
inline std::wstring widen(const std::string& s);
}
#endif

/// The pacwiz program the client starts.
/// @return the environment variable `PACWIZ_CORE` when it is set, else `pacwiz` in an absolute
///   `PATH` entry (never the current folder)
/// @throws std::runtime_error when neither is there
inline std::string bin() {
    const char* b = std::getenv("PACWIZ_CORE");
    if (b && *b) return b;
    // Only absolute entries: Windows looks in the current folder before PATH, so a bare "pacwiz"
    // would run a pacwiz.exe left in whatever folder this runs from (CWE-427).
    const char* pv = std::getenv("PATH");
    const std::string path = pv ? pv : "";
#ifdef _WIN32
    const char sep = ';';
    // only .exe and .com: a .cmd or .bat earlier on PATH would run through cmd.exe, which reads
    // the arguments as commands of its own
    const std::string exts = ".exe;.com";
#else
    const char sep = ':';
#endif
    for (std::size_t i = 0; i <= path.size();) {
        std::size_t j = path.find(sep, i);
        if (j == std::string::npos) j = path.size();
        const std::string d = path.substr(i, j - i);
        i = j + 1;
#ifdef _WIN32
        auto slash = [](char c) { return c == '\\' || c == '/'; };
        // C:\... or \\host\...
        bool abs = (d.size() > 2 && d[1] == ':' && slash(d[2])) || (d.size() > 1 && slash(d[0]) && slash(d[1]));
        if (!abs) continue;
        for (std::size_t k = 0; k <= exts.size();) {
            std::size_t m = exts.find(';', k);
            if (m == std::string::npos) m = exts.size();
            const std::string e = exts.substr(k, m - k);
            k = m + 1;
            if (e.empty()) continue;
            const std::string f = d + "\\pacwiz" + e;
            DWORD at = GetFileAttributesW(detail::widen(f).c_str());
            if (at != INVALID_FILE_ATTRIBUTES && !(at & FILE_ATTRIBUTE_DIRECTORY)) return f;
        }
#else
        if (d.empty() || d[0] != '/') continue;
        const std::string f = d + "/pacwiz";
        struct stat st {};
        if (stat(f.c_str(), &st) == 0 && S_ISREG(st.st_mode) && access(f.c_str(), X_OK) == 0) return f;
#endif
    }
    throw std::runtime_error("pacwiz is not on PATH; install it or set PACWIZ_CORE");
}

namespace detail {
#ifdef _WIN32
inline std::wstring widen(const std::string& s) {
    if (s.empty()) return {};
    int n = MultiByteToWideChar(CP_UTF8, 0, s.data(), static_cast<int>(s.size()), nullptr, 0);
    std::wstring w(static_cast<std::size_t>(n), L'\0');
    MultiByteToWideChar(CP_UTF8, 0, s.data(), static_cast<int>(s.size()), w.data(), n);
    return w;
}
// Quote one argument for CreateProcess (the rules CommandLineToArgvW reverses).
inline std::wstring warg(const std::string& a) {
    std::wstring w = widen(a), o = L"\"";
    std::size_t bs = 0;
    for (wchar_t c : w) {
        if (c == L'\\') { ++bs; continue; }
        if (c == L'"') o.append(bs * 2 + 1, L'\\');
        else o.append(bs, L'\\');
        bs = 0;
        o += c;
    }
    o.append(bs * 2, L'\\');
    return o + L"\"";
}

class Proc {
    HANDLE in_ = nullptr, out_ = nullptr;
    PROCESS_INFORMATION pi_{};
    std::string buf_;

   public:
    explicit Proc(const std::vector<std::string>& argv) {
        SECURITY_ATTRIBUTES sa{sizeof sa, nullptr, TRUE};
        HANDLE cin_r, cin_w, cout_r, cout_w;
        if (!CreatePipe(&cin_r, &cin_w, &sa, 0) || !CreatePipe(&cout_r, &cout_w, &sa, 0))
            throw std::runtime_error("CreatePipe failed");
        SetHandleInformation(cin_w, HANDLE_FLAG_INHERIT, 0);
        SetHandleInformation(cout_r, HANDLE_FLAG_INHERIT, 0);
        std::wstring cmd;
        for (auto& a : argv) { if (!cmd.empty()) cmd += L' '; cmd += warg(a); }
        STARTUPINFOW si{};
        si.cb = sizeof si;
        si.dwFlags = STARTF_USESTDHANDLES;
        si.hStdInput = cin_r;
        si.hStdOutput = cout_w;
        si.hStdError = GetStdHandle(STD_ERROR_HANDLE);
        BOOL ok = CreateProcessW(nullptr, cmd.data(), nullptr, nullptr, TRUE, CREATE_NO_WINDOW, nullptr, nullptr, &si, &pi_);
        CloseHandle(cin_r);
        CloseHandle(cout_w);
        if (!ok) { CloseHandle(cin_w); CloseHandle(cout_r); throw std::runtime_error("cannot start " + argv[0]); }
        in_ = cin_w;
        out_ = cout_r;
    }
    Proc(const Proc&) = delete;
    Proc& operator=(const Proc&) = delete;
    void send(const std::string& s) {
        DWORD n = 0;
        for (std::size_t off = 0; off < s.size(); off += n)
            if (!WriteFile(in_, s.data() + off, static_cast<DWORD>(s.size() - off), &n, nullptr)) throw std::runtime_error("pacwiz closed");
    }
    void close_in() { if (in_) { CloseHandle(in_); in_ = nullptr; } }
    bool line(std::string& l) {
        char tmp[65536];
        while (true) {
            auto p = buf_.find('\n');
            if (p != std::string::npos) { l = buf_.substr(0, p); buf_.erase(0, p + 1); return true; }
            DWORD n = 0;
            if (!ReadFile(out_, tmp, sizeof tmp, &n, nullptr) || n == 0) { l = buf_; buf_.clear(); return !l.empty(); }
            buf_.append(tmp, n);
        }
    }
    int wait() {
        close_in();
        WaitForSingleObject(pi_.hProcess, INFINITE);
        DWORD code = 1;
        GetExitCodeProcess(pi_.hProcess, &code);
        return static_cast<int>(code);
    }
    ~Proc() {
        close_in();
        if (out_) CloseHandle(out_);
        if (pi_.hProcess) { WaitForSingleObject(pi_.hProcess, INFINITE); CloseHandle(pi_.hProcess); CloseHandle(pi_.hThread); }
    }
};
#else
class Proc {
    int fd_ = -1;  // our end of a socketpair: writes reach the child's stdin, reads its stdout
    pid_t pid_ = -1;
    int status_ = -1;
    std::string buf_;

   public:
    explicit Proc(const std::vector<std::string>& argv) {
        int sv[2];
        if (socketpair(AF_UNIX, SOCK_STREAM, 0, sv) != 0) throw std::runtime_error("socketpair failed");
#ifdef SO_NOSIGPIPE
        int one = 1;
        setsockopt(sv[0], SOL_SOCKET, SO_NOSIGPIPE, &one, sizeof one);
#endif
        std::vector<char*> args;
        for (auto& a : argv) args.push_back(const_cast<char*>(a.c_str()));
        args.push_back(nullptr);
        pid_ = fork();
        if (pid_ < 0) { ::close(sv[0]); ::close(sv[1]); throw std::runtime_error("fork failed"); }
        if (pid_ == 0) {
            dup2(sv[1], 0);
            dup2(sv[1], 1);
            ::close(sv[0]);
            ::close(sv[1]);
            execvp(args[0], args.data());
            _exit(127);
        }
        ::close(sv[1]);
        fd_ = sv[0];
    }
    Proc(const Proc&) = delete;
    Proc& operator=(const Proc&) = delete;
    void send(const std::string& s) {
#ifdef MSG_NOSIGNAL
        const int fl = MSG_NOSIGNAL;
#else
        const int fl = 0;
#endif
        for (std::size_t off = 0; off < s.size();) {
            ssize_t n = ::send(fd_, s.data() + off, s.size() - off, fl);
            if (n <= 0) throw std::runtime_error("pacwiz closed");
            off += static_cast<std::size_t>(n);
        }
    }
    void close_in() { if (fd_ >= 0) shutdown(fd_, SHUT_WR); }
    bool line(std::string& l) {
        char tmp[65536];
        while (true) {
            auto p = buf_.find('\n');
            if (p != std::string::npos) { l = buf_.substr(0, p); buf_.erase(0, p + 1); return true; }
            ssize_t n = ::read(fd_, tmp, sizeof tmp);
            if (n <= 0) { l = buf_; buf_.clear(); return !l.empty(); }
            buf_.append(tmp, static_cast<std::size_t>(n));
        }
    }
    int wait() {
        close_in();
        if (pid_ > 0) {
            int st = 0;
            waitpid(pid_, &st, 0);
            pid_ = -1;
            status_ = WIFEXITED(st) ? WEXITSTATUS(st) : 128;
        }
        return status_;
    }
    ~Proc() {
        wait();
        if (fd_ >= 0) ::close(fd_);
    }
};
#endif
}  // namespace detail

// ---------------------------------------------------------------- client
/// What a tool returned.
struct Result {
    /// The tool's output: for Client::run(), what the R code printed, then its messages,
    /// warnings and errors.
    std::string text;
    /// True when the tool reported a failure, such as an R error or a refused install.
    bool is_error = false;
};

/// A running `pacwiz serve`, with a lab of its own.
///
/// Every call runs in that lab, so packages added with install() are there for later run()
/// calls. The process stops when the Client is destroyed; the lab is kept. Not safe to share
/// between threads without a lock.
///
/// @code
/// pacwiz::Client c;
/// std::cout << c.run("print(6 * 7)").text;   // [1] 42
/// @endcode
class Client {
    detail::Proc p_;
    long id_ = 0;

    static std::vector<std::string> argv(bool allow_install) {
        std::vector<std::string> a{bin(), "serve"};
        if (allow_install) a.push_back("--allow-install");
        return a;
    }

   public:
    /// Starts `pacwiz serve` and completes the MCP handshake.
    /// @param allow_install let install() add packages to the lab's own library; your own
    ///   libraries are never changed
    /// @throws std::runtime_error when the program cannot be started (see bin()) or closes
    explicit Client(bool allow_install = false) : p_(argv(allow_install)) {
        rpc("initialize", Object{{"protocolVersion", "2025-06-18"}});
    }

    /// Sends one MCP request and returns its result.
    /// @param method the JSON-RPC method, such as `"tools/list"`
    /// @param params its parameters
    /// @return the result member of the reply
    /// @throws std::runtime_error when pacwiz returns an error or has closed
    Value rpc(const std::string& method, Value params) {
        Object req{{"jsonrpc", "2.0"}, {"id", static_cast<double>(++id_)}, {"method", method}, {"params", std::move(params)}};
        p_.send(dump(Value(std::move(req))) + "\n");
        std::string l;
        if (!p_.line(l)) throw std::runtime_error("pacwiz closed (is `" + bin() + "` installed?)");
        Value r = parse(l);
        if (!r["error"].is_null()) throw std::runtime_error(r["error"]["message"].str());
        return r["result"];
    }

    /// The tools this pacwiz offers.
    /// @return their names, such as `run`, `find` and `help`
    std::vector<std::string> tools() {
        std::vector<std::string> n;
        Value r = rpc("tools/list", Object{});
        for (auto& t : r["tools"].arr()) n.push_back(t["name"].str());
        return n;
    }

    /// Calls any tool by name.
    /// @param tool a name from tools()
    /// @param args the tool's arguments, as its schema gives them
    /// @return the tool's text; a failure inside the tool comes back with is_error set
    /// @throws std::runtime_error when pacwiz refuses the call (an unknown tool, for one)
    Result call(const std::string& tool, Object args) {
        Value r = rpc("tools/call", Object{{"name", tool}, {"arguments", std::move(args)}});
        Result o;
        o.is_error = r["isError"].boolean();
        if (auto c = std::get_if<Array>(&r["content"].v); c && !c->empty()) o.text = (*c)[0]["text"].str();
        return o;
    }

    /// Runs R code in a new R process inside the lab (`--vanilla`, the lab's library first).
    /// An R error does not throw: it comes back with is_error set.
    /// @param code R code, one or more lines
    /// @return what the code printed, then its messages, warnings and errors
    Result run(const std::string& code) { return call("run", {{"code", code}}); }
    /// Searches CRAN, r-universe and GitHub for R packages.
    /// @param q words to search for, such as `"negative binomial mixed model"`
    /// @return the packages found
    Result find(const std::string& q) { return call("find", {{"query", q}}); }
    /// Reads a package's help.
    /// @param pkg the package name
    /// @param topic a help topic, such as a function name; empty for the package's index
    /// @return the help text
    Result help(const std::string& pkg, const std::string& topic = "") { return call("help", {{"pkg", pkg}, {"topic", topic}}); }
    /// Installs packages into the lab's own library. Refused, with is_error set, unless the
    /// Client was started with allow_install.
    /// @param pkgs `"pkg"` (CRAN), `"user/pkg"` (r-universe) or `"github:owner/repo"`
    /// @return the install log
    Result install(const std::vector<std::string>& pkgs) {
        Array a(pkgs.begin(), pkgs.end());
        return call("install", {{"pkgs", std::move(a)}});
    }
};

/// Asks a model a research question; it answers by running code.
///
/// Runs `pacwiz aye --json`: the model writes and runs code in a new lab, in the operating
/// system's sandbox, and every step is kept there.
/// @param question the question, in plain words
/// @param model `provider:model`, such as `"ollama:qwen3.5:4b"`, `"anthropic"`,
///   `"openai:gpt-5"`, `"gemini"`, `"deepseek"`, `"openrouter"` or `"claude"`; empty lets
///   pacwiz choose (its model setting, else the first API key in the environment, Claude Code,
///   then a local Ollama model)
/// @param allow_install let the model install packages into the lab's own library
/// @return the answer object: `answer`, `model`, `lab`, `steps`, `tokens_in`, `tokens_out`,
///   `cost_usd` and `secs`
/// @throws std::runtime_error when pacwiz fails, for example with no model available
inline Value aye(const std::string& question, const std::string& model = "", bool allow_install = false) {
    std::vector<std::string> a{bin(), "aye", "--json", "-q"};
    if (!model.empty()) { a.push_back("-m"); a.push_back(model); }
    if (allow_install) a.push_back("--allow-install");
    // "--": a question that starts with "-" is the question, not an option
    a.push_back("--");
    a.push_back(question);
    detail::Proc p(a);
    p.close_in();
    std::string l, all;
    while (p.line(l)) all += l;
    if (p.wait() != 0) throw std::runtime_error("pacwiz aye failed");
    return parse(all);
}

}  // namespace pacwiz
#endif
