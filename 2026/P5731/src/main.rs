use std::io::{self, Read};

enum Direction {
    U,
    D,
    L,
    R,
}

impl Direction {
    fn delta(&self) -> (isize, isize) {
        match self {
            Direction::U => (-1, 0),
            Direction::D => (1, 0),
            Direction::L => (0, -1),
            Direction::R => (0, 1),
        }
    }
    fn next(&self) -> Direction {
        match self {
            Direction::U => Direction::R,
            Direction::D => Direction::L,
            Direction::L => Direction::U,
            Direction::R => Direction::D,
        }
    }
}
struct Pos {
    x: usize,
    y: usize,
    maxx: usize,
    maxy: usize,
}
impl Pos {
    fn exceed(&self, d: &Direction) -> bool {
        match d {
            Direction::U => self.x == 0,
            Direction::D => self.x == self.maxx,
            Direction::L => self.y == 0,
            Direction::R => self.y == self.maxy,
        }
    }
    fn add(&mut self, delta: (isize, isize)) {
        self.x = self.x.wrapping_add_signed(delta.0);
        self.y = self.y.wrapping_add_signed(delta.1);
    }
    fn virtual_add(&mut self, delta: (isize, isize)) -> (usize, usize) {
        (
            self.x.wrapping_add_signed(delta.0),
            self.y.wrapping_add_signed(delta.1),
        )
    }
    fn step(&mut self, d: &Direction) {
        self.add(d.delta());
    }
    fn virtual_step(&mut self, d: &Direction) -> (usize, usize) {
        self.virtual_add(d.delta())
    }
}

fn main() {
    let mut out: [[i16; 10]; 10] = [[0i16; 10]; 10];
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    let number: usize = input.trim().parse().unwrap();
    let mut p: Pos = Pos {
        x: 0,
        y: 0,
        maxx: number - 1,
        maxy: number - 1,
    };
    let mut d: Direction = Direction::R;
    let mut i: i16 = 1;
    loop {
        out[p.x][p.y] = i;
        i += 1;
        if p.exceed(&d) || out[p.virtual_step(&d).0][p.virtual_step(&d).1] != 0 {
            d = d.next();
            if p.exceed(&d) || out[p.virtual_step(&d).0][p.virtual_step(&d).1] != 0 {
                break;
            }
        }
        p.step(&d);
    }

    for i in 0..number {
        for j in 0..number {
            print!("{:3}", out[i][j]);
        }
        print!("\n");
    }
}
