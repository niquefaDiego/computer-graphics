use {
     crate::color::{Rgb, PaintOver, MixByQuarters},
     std::{ops},
     std::fmt,
};

#[derive(Clone, Copy)]
struct P {
    x: f32,
    y: f32
}

impl fmt::Debug for P {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}

impl fmt::Display for P {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}

impl<'a,'b> ops::Sub<&'b P> for &'a P {
    type Output = P;
    fn sub(self, other: &'b P) -> P {
        P{x: self.x - other.x, y: self.y - other.y}
    }
}

impl<'a,'b> ops::Add<&'b P> for &'a P {
    type Output = P;
    fn add(self, other: &'b P) -> P {
        P{x: self.x + other.x, y: self.y + other.y}
    }
}


impl P {
    fn cross(self, other: Self) -> f32 { self.x * other.y - self.y * other.x }
    fn scale(self, s: f32) -> P { P{x: self.x * s, y: self.y * s} }
    fn dot(self, other: Self) -> f32 { self.x * other.x + self.y * other.y }
    fn sqr_magnitude(self) -> f32 { self.x*self.x + self.y*self.y }
//    fn unit(self) -> Self {
//        let len = self.x.hypot(self.y);
//        P { x: self.x / len, y: self.y / len }
//    }
}

const EPS: f32 = 1e-6;
const SUBPIXELS: [P; 4] = [
    P { x: 0.25, y: 0.25 },
    P { x: 0.75, y: 0.25 },
    P { x: 0.25, y: 0.75 },
    P { x: 0.75, y: 0.75 }
];

fn sqr(x: i32) -> i32 { x * x }
fn dist(a: &P, b: &P) -> f32 { (a.x-b.x).hypot(a.y-b.y) }
fn sign(f: f32) -> i32 {
    if f > EPS { 1 } else { if f < -EPS { -1 } else { 0 } }
}

fn distance_point_to_segment(p: &P, a: &P, b: &P) -> f32 {
    let ab = b - a;
    let ab_sqr = ab.sqr_magnitude();
    let t = (p-a).dot(ab) / ab_sqr;
    let t = match t {
        _ if t < 0.0 => 0.0,
        _ if t > 1.0 => 1.1,
        _ => t
    };
    let intersec = a + &ab.scale(t);
    let d = dist(&intersec, p);
    d
}

// Cuts segments a-b so that it's completely in the right side of line c->d.
// Returns false if the segment a-b becomes of length 0.
fn cut_segment_with_line(a: P, b: P, c: &P, d: &P) -> (P, P, bool) {
    let (cd, ca, cb) = (d-c, &a-c, &b-c);
    let sign_a = sign(cd.cross(ca));
    let sign_b = sign(cd.cross(cb));
    // segment is completely on the right side of the line
    if sign_a >= 0 && sign_b >= 0 {
        return (a, b, true);
    }
    // segment is completely on the left side of the line, so we return false
    if sign_a <= 0 && sign_b <= 0 {
        return (a, b, false);
    }

    let ab = &b-&a;
    let t = (c-&a).cross(cd) / ab.cross(cd);
    // intersection is either not strictly in the segment (it might be a or b)
    if t <= EPS || t+EPS >= 1.0 {
        return (a, b, true)
    }

    let intersection = &a + &ab.scale(t);
    if sign_a > 0 {
        (a, intersection, true)
    } else {
        (intersection, b, true)
    }
}


pub trait Canvas<C=Rgb> where C: Copy
{
    /// Gets the width of the canvas, valid x coordinates are 0..width-1
    fn width(&self) -> usize;

    /// Gets the height of the canvas, valid y coordinates are 0..height-1
    fn height(&self) -> usize;

    /// No bounds checking on this method, only use if you can guarantee x and y are valid
    fn get_pixel_unsafe(&self, x: usize, y: usize) -> C;

    /// No bounds checking on this method, only use if you can guarantee x and y are valid
    fn set_pixel_unsafe(&mut self, x: usize, y: usize, color: C);

    /// Gets the given pixel, returns None if out of bounds
    fn get_pixel(&self, x: i32, y: i32) -> Option<C> {
        if x < 0 || y < 0 { return None; }
        if (x as usize) >= self.width() || (y as usize) >= self.height() {
            return None;
        }
        Some(self.get_pixel_unsafe(x as usize, y as usize))
    }

    /// Sets the given pixel, does nothing if out of bounds
    fn set_pixel(&mut self, x: i32, y: i32, color: C) {
        if x < 0 || y < 0 { return; }
        if (x as usize) >= self.width() && (y as usize) >= self.height() {
            return;
        }
        self.set_pixel_unsafe(x as usize, y as usize, color);
    }

    /// Draw and fill a rectanble with sides parallel to the x and y axis using the given color.
    fn fill_rect<T>(&mut self, sx: i32, sy: i32, bx: i32, by: i32, color: T)
        where T: PaintOver<C>
    {
        let fr_y = std::cmp::max(sy, 0) as usize;
        let fr_x = std::cmp::max(sx, 0) as usize;
        let to_y = std::cmp::min(by, (self.height()-1) as i32) as usize;
        let to_x = std::cmp::min(bx, (self.width()-1) as i32) as usize;
        for py in fr_y..=to_y {
            for px in fr_x..=to_x {
                let new_color = color.over(self.get_pixel_unsafe(px, py));
                self.set_pixel_unsafe(px , py , new_color);
            }
        }
    }

    /// Fills an inscribed circle within a square with top-left corner `(x, y)` and side length
    /// `size` with the specified color.
    fn fill_inscribed_circle<T>(&mut self, x: i32, y: i32, size: i32, color: T)
        where T: MixByQuarters<C>
    {
        let size = size as i32;
        let fr_y = std::cmp::max(y, 0);
        let fr_x = std::cmp::max(x, 0);
        let to_y = std::cmp::min(y+size, self.height() as i32);
        let to_x = std::cmp::min(x+size, self.width() as i32);
        let threshold = 4 * size * size; // (4*radius)^2, radius = size/2
        for py in fr_y..to_y {
            for px in fr_x..to_x {
                let mut count: usize = 0;

                let dx = sqr(4*x+2*size - 4*px - 1);
                let dy = sqr(4*y+2*size - 4*py - 1);
                if dx + dy <= threshold { count += 1; }

                let dx = sqr(4*x+2*size - 4*px - 1);
                let dy = sqr(4*y+2*size - 4*py - 3);
                if dx + dy <= threshold { count += 1; }

                let dx = sqr(4*x+2*size - 4*px - 3);
                let dy = sqr(4*y+2*size - 4*py - 1);
                if dx + dy <= threshold { count += 1; }

                let dx = sqr(4*x+2*size - 4*px - 3);
                let dy = sqr(4*y+2*size - 4*py - 3);
                if dx + dy <= threshold { count += 1; }

                let new_color = color.mix_by_quarters(
                    self.get_pixel_unsafe(px as usize, py as usize),
                    count); 
                self.set_pixel_unsafe(px as usize, py as usize, new_color);
            }
        }
    }

    fn draw_line<T>(&mut self, x1: i32, y1: i32, x2: i32, y2: i32, color: T)
        where T: PaintOver<C> + MixByQuarters<C>
            + std::fmt::Debug + Copy, C: std::fmt::Debug // TODO delete Debug trait here
    {
        // draw a vertical line it's a trivial case we handle separately,
        // so that we can work with the line equation: y = mx + c
        if x1 == x2 {
            let x = x1 as usize;
            let (y1, y2) = if y1 < y2 { (y1, y2) } else { (y2, y1) };
            if y2 < 0 || y1 >= self.height() as i32 {
                return ()
            }
            let y1 = y1.max(0) as usize;
            let y2 = y2.min((self.width() as i32) - 1) as usize;
            for y in y1..=y2 {
                let new_color = color.over(self.get_pixel_unsafe(x, y));
                self.set_pixel_unsafe(x, y, new_color);
            }
            return ()
        }

        let x1 = (x1 as f32) + 0.5;
        let x2 = (x2 as f32) + 0.5;
        let y1 = (y1 as f32) + 0.5;
        let y2 = (y2 as f32) + 0.5;
        let (mut fr, mut to) = if x1 < x2 {
            (P{x: x1, y: y1}, P{x: x2, y: y2})
        } else {
            (P{x: x2, y: y2}, P{x: x1, y: y1})
        };

        let corners = [
            P { x: 0.0, y: 0.0 },
            P { x: self.width() as f32, y: 0.0 },
            P { x: self.width() as f32, y: self.height() as f32 },
            P { x: 0.0, y: self.height() as f32 },
        ];
        for i in 0..corners.len() {
            let (new_fr, new_to, ok) = cut_segment_with_line(fr, to, &corners[i], &corners[(i+1)%corners.len()]);
            if !ok { return (); }
            fr = new_fr;
            to = new_to;
        }

        let m = (y2-y1) / (x2-x1);
        let c = y1 - m * x1;
        let fr_x = ((fr.x - 0.5) as i32).max(0_i32) as usize;
        let to_x = ((to.x + 0.5) as usize).min(self.width()-1);
        for x in fr_x..=to_x {
            let y0 = ((x as f32) + 0.0) * m + c;
            let y1 = ((x as f32) + 1.0) * m + c;
            let (fr_y, to_y) = if y0 < y1 { (y0, y1) } else { (y1, y0) }; 
            let fr_y = (fr_y as i32).max(0_i32) as usize;
            let to_y = (to_y.ceil() as i32).min(self.height() as i32-1) as usize;
            for y in fr_y..=to_y-1 {
                let mut count = 0;
                // top left coordinate of pixel
                let top_left = P { x: x as f32, y: y as f32 };
                for i in 0..SUBPIXELS.len() {
                    let p = &top_left + &SUBPIXELS[i];
                    if distance_point_to_segment(&p, &fr, &to) <= 0.5 + EPS {
                        count += 1;
                    }
                }
                let new_color = color.mix_by_quarters(
                    self.get_pixel_unsafe(x, y),
                    count);
                self.set_pixel_unsafe(x, y, new_color);
            }
        }
    }
}
