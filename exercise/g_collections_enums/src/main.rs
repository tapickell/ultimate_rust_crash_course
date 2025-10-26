// Silence some warnings that could distract from the exercise
#![allow(unused_variables, unused_mut, dead_code)]

#[derive(Copy, Clone)]
enum Shot {
    Bullseye,
    Hit(f64),
    Miss,
}

impl Shot {
    fn points(self) -> i32 {
        match self {
            Shot::Bullseye => 5,
            Shot::Hit(distance) if distance < 3.0 => 2,
            Shot::Hit(distance) => 1,
            Shot::Miss => 0,
        }
    }
}
//impl Iterator for Shot {
//    type Item = &i32;
//    fn next(&mut self) -> Option<Self::Item> {
//        Some(&self.points())
//    }
//}

fn main() {
    // Simulate shooting a bunch of arrows and gathering their coordinates on the target.
    let arrow_coords: Vec<Coord> = get_arrow_coords(5);
    let mut shots: Vec<Shot> = Vec::new();

    for coord in arrow_coords {
        coord.print_description();
        let shot = match coord.distance_from_center() {
            d if d < 1.0 => Shot::Bullseye,
            d if d <= 5.0 => Shot::Hit(d),
            _ => Shot::Miss,
        };
        shots.push(shot);
    }

    let total_iter: i32 = shots.iter().map(|shot| shot.points()).sum();

    let mut total = 0;
    for shot in shots {
        total += shot.points()
    }

    println!("Final point total is: {}", total);
    println!("Final point total is: {}", total_iter);
}

// A coordinate of where an Arrow hit
#[derive(Debug)]
struct Coord {
    x: f64,
    y: f64,
}

impl Coord {
    fn distance_from_center(&self) -> f64 {
        (self.x.powf(2.0) + self.y.powf(2.0)).sqrt()
    }
    fn print_description(&self) {
        println!(
            "coord is {:.1} away, at ({:.1}, {:.1})",
            self.distance_from_center(),
            self.x,
            self.y
        );
    }
}

// Generate some random coordinates
fn get_arrow_coords(num: u32) -> Vec<Coord> {
    let mut coords: Vec<Coord> = Vec::new();
    for _ in 0..num {
        let coord = Coord {
            x: (rand::random::<f64>() - 0.5) * 12.0,
            y: (rand::random::<f64>() - 0.5) * 12.0,
        };
        coords.push(coord);
    }
    coords
}
