/// A point in the plane.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

/// Where a point lies relative to the axes.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Quadrant {
    OnAxis,
    First,
    Second,
    Third,
    Fourth,
}

/// The point halfway between `a` and `b`.
#[unsafe(no_mangle)]
pub extern "C" fn point_midpoint(a: Point, b: Point) -> Point {
    Point {
        x: (a.x + b.x) / 2.0,
        y: (a.y + b.y) / 2.0,
    }
}

/// Which quadrant `p` is in.
#[unsafe(no_mangle)]
pub extern "C" fn point_quadrant(p: Point) -> Quadrant {
    if p.x == 0.0 || p.y == 0.0 {
        return Quadrant::OnAxis;
    }
    match (p.x > 0.0, p.y > 0.0) {
        (true, true) => Quadrant::First,
        (false, true) => Quadrant::Second,
        (false, false) => Quadrant::Third,
        (true, false) => Quadrant::Fourth,
    }
}

#[cfg(test)]
mod tests {
    use super::{Point, Quadrant, point_midpoint, point_quadrant};

    #[test]
    fn finds_midpoints_and_quadrants() {
        let mid = point_midpoint(Point { x: -4.0, y: 2.0 }, Point { x: 0.0, y: -6.0 });
        assert_eq!(mid, Point { x: -2.0, y: -2.0 });
        assert_eq!(point_quadrant(mid), Quadrant::Third);
        assert_eq!(point_quadrant(Point { x: 0.0, y: 5.0 }), Quadrant::OnAxis);
    }
}
