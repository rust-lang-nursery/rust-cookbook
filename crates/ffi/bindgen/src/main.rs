/// The declarations bindgen generated from `src/geometry.h`.
mod ffi {
    include!(concat!(env!("OUT_DIR"), "/bindings.rs"));
}

use ffi::Point;

/// Distance between two points, computed in C.
fn distance(a: &Point, b: &Point) -> f64 {
    // SAFETY: both references are valid `Point`s for the whole call, and the C function only
    // reads through them.
    unsafe { ffi::point_distance(a, b) }
}

/// Moves a point in place, in C.
fn translate(p: &mut Point, dx: f64, dy: f64) {
    // SAFETY: `p` is a valid, exclusive `Point` for the whole call, and the C function only
    // writes its two fields.
    unsafe { ffi::point_translate(p, dx, dy) }
}

fn main() {
    let origin = Point { x: 0.0, y: 0.0 };
    let mut p = Point { x: 3.0, y: 4.0 };
    println!(
        "({}, {}) is {} from the origin",
        p.x,
        p.y,
        distance(&origin, &p)
    );

    translate(&mut p, 1.0, -1.0);
    println!("moved to ({}, {})", p.x, p.y);
}

#[cfg(test)]
mod tests {
    use super::{Point, distance, translate};

    #[test]
    fn calls_into_c_through_the_generated_bindings() {
        let mut p = Point { x: 3.0, y: 4.0 };
        assert_eq!(distance(&Point { x: 0.0, y: 0.0 }, &p), 5.0);
        translate(&mut p, 1.0, -1.0);
        assert_eq!((p.x, p.y), (4.0, 3.0));
    }
}
