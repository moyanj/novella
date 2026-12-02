#include "novella_rt.h"

/* 使用 C 标准 ABI 声明，避免交叉构建这个薄适配层时依赖宿主的 stdlib.h。 */
extern void* malloc(size_t size);
extern void free(void* ptr);
extern _Noreturn void abort(void);

/* libc 依赖仅存在于 hosted provider；裸机归档不包含本对象文件。 */
void* novella_platform_alloc(size_t size) {
    return malloc(size);
}

void novella_platform_free(void* ptr) {
    free(ptr);
}

_Noreturn void novella_platform_panic(unsigned code) {
    (void)code;
    abort();
}
