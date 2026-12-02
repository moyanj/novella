#include <stddef.h>
#include <stdint.h>

/* main 包装只传递宿主给出的参数，不在这里分配或解释字符串。 */
static int32_t host_argc = -1;
static char** host_argv;
void novella_host_args_init(int32_t argc, char** argv) { host_argc = argc; host_argv = argv; }
int64_t novella_host_args_count(void) { return host_argc < 0 ? -61 : host_argc; }
const char* novella_host_arg(int32_t index) { return host_argv[index]; }

#if defined(__linux__)
#include <spawn.h>

/* 仅暴露 glibc opaque 类型大小与环境地址；控制流程在 Novella 中。 */
extern char** environ;
size_t novella_host_actions_size(void) { return sizeof(posix_spawn_file_actions_t); }
char** novella_host_environ(void) { return environ; }

#endif
