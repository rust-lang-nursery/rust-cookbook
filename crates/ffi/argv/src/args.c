#include <stdio.h>

/* Stands in for a C library that takes the program's arguments, such as an
 * `init(argc, argv)` function. Walks `argv` to its NULL terminator, printing
 * each argument, and returns how many it found. */
int print_args(int argc, char **argv) {
    int n = 0;
    while (argv[n] != NULL) {
        printf("argv[%d] = %s\n", n, argv[n]);
        n++;
    }
    printf("argc = %d\n", argc);
    fflush(stdout);
    return n;
}
