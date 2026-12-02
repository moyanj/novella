#include <stdint.h>

#if defined(__linux__)
/* 指令及寄存器约束是机器边界；不调用 libc 的 syscall/errno 包装。 */
int64_t novella_host_syscall(uint64_t number, uint64_t first, uint64_t second,
                             uint64_t third, uint64_t fourth, uint64_t fifth, uint64_t sixth) {
#if defined(__x86_64__)
    register uint64_t r10 __asm__("r10") = fourth;
    register uint64_t r8 __asm__("r8") = fifth;
    register uint64_t r9 __asm__("r9") = sixth;
    int64_t result;
    __asm__ volatile("syscall" : "=a"(result) : "a"(number), "D"(first), "S"(second),
                     "d"(third), "r"(r10), "r"(r8), "r"(r9) : "rcx", "r11", "memory", "cc");
    return result;
#elif defined(__aarch64__)
    register uint64_t x8 __asm__("x8") = number;
    register uint64_t x0 __asm__("x0") = first;
    register uint64_t x1 __asm__("x1") = second;
    register uint64_t x2 __asm__("x2") = third;
    register uint64_t x3 __asm__("x3") = fourth;
    register uint64_t x4 __asm__("x4") = fifth;
    register uint64_t x5 __asm__("x5") = sixth;
    __asm__ volatile("svc #0" : "+r"(x0) : "r"(x8), "r"(x1), "r"(x2), "r"(x3), "r"(x4), "r"(x5) : "memory", "cc");
    return (int64_t)x0;
#else
#error Unsupported Linux architecture
#endif
}
#endif
