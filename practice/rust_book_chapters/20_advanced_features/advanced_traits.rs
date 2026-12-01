use std::ops::Add;

#[derive(Debug, Copy, Clone, PartialEq)]
struct Point {
    x: i32,
    y: i32,
}

impl Add for Point {
    type Output = Point;

    fn add(self, other: Point) -> Self::Output {
        Point {
            x: self.x + other.x,
            y: self.y + other.y,
        }
    }
}

fn main() {
    let p1: Point = Point {
        x: 1,
        y: 2,
    };
    
    let p2: Point = Point {
        x: 3,
        y: 4,
    };

    println!("{:?}", p1 + p2);
}