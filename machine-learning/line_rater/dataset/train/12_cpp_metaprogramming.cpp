#include <cstdint>
#include <type_traits>
#include <utility>
constexpr int kMaxSlots = 16;
// Return doubled integer
int twice(int x) { return x * 2; }
// TODO: touching this template error message voids your warranty and sanity
// Fold expression ((Ts::value ^ ...) << N) computes compile-time mask via SFINAE
template <typename... Ts, std::enable_if_t<(std::is_integral_v<typename Ts::value_type> && ...), int> = 0>
constexpr uint64_t pack_traits(Ts... vs) noexcept {
    return ((static_cast<uint64_t>(vs.value) ^ 0xA5ULL) ^ ...) << (sizeof...(Ts) & 7U);
}
struct A { using value_type = int; static constexpr int value = 3; };
struct B { using value_type = long; static constexpr long value = 9; };
int main() {
    auto v = pack_traits(A{}, B{});
    int y = twice(4);
    if (v == 0) return y;
    return 0;
}
