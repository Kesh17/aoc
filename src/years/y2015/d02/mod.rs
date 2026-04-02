#[derive(Debug)]
struct Prism {
    length: u32,
    width: u32,
    height: u32,
}

impl Prism {
    fn new(length: u32, width: u32, height: u32) -> Prism {
        Prism {
            length,
            width,
            height,
        }
    }

    fn area(&self) -> u32 {
        (2 * self.length * self.width)
            + (2 * self.width * self.height)
            + (2 * self.height * self.length)
    }

    fn area_ribbon(&self) -> u32 {
        self.length * self.width * self.height
    }

    fn smallest_side_area(&self) -> (u32, u32) {
        let max = self.length.max(self.width).max(self.height);
        if max == self.length {
            (self.width, self.height)
        } else if max == self.width {
            (self.length, self.height)
        } else {
            (self.length, self.width)
        }
    }
}

fn part_1(input: &Vec<Prism>) -> u32 {
    input.iter().fold(0, |sum, x| {
        let (a, b) = x.smallest_side_area();
        sum + (x.area() + (a * b))
    })
}
fn part_2(input: &Vec<Prism>) -> u32 {
    input.iter().fold(0, |sum, x| {
        let (a, b) = x.smallest_side_area();
        sum + x.area_ribbon() + (2 * a + 2 * b)
    })
}

fn parse(input: &str) -> Vec<Prism> {
    input
        .lines()
        .map(|x| {
            let parts: Vec<u32> = x.split('x').map(|s| s.parse().unwrap()).collect();
            Prism::new(parts[0], parts[1], parts[2])
        })
        .collect()
}
pub fn run() {
    let input = include_str!("input");
    let input = parse(input);
    // println!("{:?}", input);
    println!("part 1 => {}\npart 2 => {}", part_1(&input), part_2(&input));
}
