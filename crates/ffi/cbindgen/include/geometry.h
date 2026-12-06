#ifndef GEOMETRY_H
#define GEOMETRY_H

#include <stdarg.h>
#include <stdbool.h>
#include <stdint.h>
#include <stdlib.h>

/**
 * Where a point lies relative to the axes.
 */
typedef enum Quadrant {
  QUADRANT_ON_AXIS,
  QUADRANT_FIRST,
  QUADRANT_SECOND,
  QUADRANT_THIRD,
  QUADRANT_FOURTH,
} Quadrant;

/**
 * A point in the plane.
 */
typedef struct Point {
  double x;
  double y;
} Point;

/**
 * The point halfway between `a` and `b`.
 */
struct Point point_midpoint(struct Point a, struct Point b);

/**
 * Which quadrant `p` is in.
 */
enum Quadrant point_quadrant(struct Point p);

#endif  /* GEOMETRY_H */
