#include "mean.h"
#include <stdio.h>

int main(void) {
  int values[] = {2, 4, 9};
  int mean = 0;
  int status = mean_i32(values, 3, &mean);
  printf("mean of 3 values: status %d, mean %d\n", status, mean);

  /* An empty array makes the Rust code panic. The program keeps running. */
  int empty_status = mean_i32(values, 0, &mean);
  printf("mean of 0 values: status %d\n", empty_status);

  return status == MEAN_OK && mean == 5 && empty_status == MEAN_PANICKED ? 0
                                                                         : 1;
}
