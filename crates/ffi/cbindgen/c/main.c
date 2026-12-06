#include <stdio.h>
#include "geometry.h"

int main(void) {
    Point a = {1.0, 2.0};
    Point b = {3.0, 6.0};
    Point mid = point_midpoint(a, b);
    printf("midpoint (%.1f, %.1f)\n", mid.x, mid.y);
    return point_quadrant(mid) == QUADRANT_FIRST ? 0 : 1;
}
