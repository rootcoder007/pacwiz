// libFuzzer target for the C++ client's JSON parser: never crashes or leaks (ASan/UBSan), and
// anything it accepts survives a write/parse/write round trip unchanged.
//   clang++ -std=c++17 -g -O1 -fsanitize=fuzzer,address,undefined fuzz.cpp -o fuzz && ./fuzz -max_total_time=600
#include "jarviz.hpp"

#include <cstdint>
#include <cstdlib>

extern "C" int LLVMFuzzerTestOneInput(const std::uint8_t* d, std::size_t n) {
    std::string s(reinterpret_cast<const char*>(d), n);
    jarviz::Value v;
    try {
        v = jarviz::parse(s);
    } catch (const std::runtime_error&) {
        return 0;
    }
    std::string a = jarviz::dump(v);
    std::string b = jarviz::dump(jarviz::parse(a));
    if (a != b) std::abort();
    return 0;
}
