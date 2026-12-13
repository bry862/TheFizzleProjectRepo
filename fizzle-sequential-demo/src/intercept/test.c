#include <unistd.h>
#include <string.h>

int main(void) {
    const char message[] = "Hello from the test program!\n";
    write(STDOUT_FILENO, message, strlen(message));
    return 0;
}