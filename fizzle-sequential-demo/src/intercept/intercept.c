#include <stdio.h>
#include <unistd.h>
#include <sys/syscall.h>

ssize_t intercepted_write(int fd, const void *buffer, size_t count) {
    const char message[] = "[INTERCEPTED] write() called\n";

    syscall(SYS_write, STDERR_FILENO, message, sizeof(message) - 1);

    return syscall(SYS_write, fd, buffer, count);
}

__attribute__((used))
static struct {
    const void *replacement;
    const void *replacee;
} interpose_write
__attribute__((section("__DATA,__interpose"))) = {
    (const void *)intercepted_write,
    (const void *)write
};