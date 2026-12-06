#ifndef GEOMETRY_H
#define GEOMETRY_H

typedef struct {
    double x;
    double y;
} Point;

/* Distance between two points. */
double point_distance(const Point *a, const Point *b);

/* Moves `p` by `dx` and `dy` in place. */
void point_translate(Point *p, double dx, double dy);

#endif
