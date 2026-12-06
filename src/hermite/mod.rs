use crate::vec_point::Point;

pub struct Hermite {
    h_base: [f64; 4],
}

impl Hermite {
    pub fn new(t: f64) -> Self {
        let t2 = f64::powi(t, 2);
        let t3 = f64::powi(t, 3);

        Self {
            h_base: [
                2.0 * t3 - 3.0 * t2 + 1.0,
                -2.0 * t3 + 3.0 * t2,
                t3 - 2.0 * t2 + t,
                t3 - t2,
            ],
        }
    }

    pub fn interpolate_at_t(&self, p1: &Point, p2: &Point, t1: &Point, t2: &Point) -> Point {
        Point {
            x: self.h_base[0] * p1.x
                + self.h_base[1] * p2.x
                + self.h_base[2] * t1.x
                + self.h_base[3] * t2.x,
            y: self.h_base[0] * p1.y
                + self.h_base[1] * p2.y
                + self.h_base[2] * t1.y
                + self.h_base[3] * t2.y,
        }
    }
}
