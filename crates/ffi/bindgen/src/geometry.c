#include <math.h>
#include "geometry.h"

double point_distance(const Point *a, const Point *b) {
    return hypot(b->x - a->x, b->y - a->y);
}

void point_translate(Point *p, double dx, double dy) {
    p->x += dx;
    p->y += dy;
}
