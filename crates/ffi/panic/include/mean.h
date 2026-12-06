#ifndef MEAN_H
#define MEAN_H

#include <stddef.h>

#define MEAN_OK 0
#define MEAN_NULL_ARGUMENT -1
#define MEAN_PANICKED -2

/* Writes the integer mean of `len` values to `*out`. Returns MEAN_OK, or an
 * error code and leaves `*out` unchanged. */
int mean_i32(const int *values, size_t len, int *out);

#endif
