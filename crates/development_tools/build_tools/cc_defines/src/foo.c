#include <stdio.h>

void print_app_info() {
#ifdef WELCOME
  printf("Welcome to ");
#endif
  printf("%s - version %s\n", APP_NAME, VERSION);
}
