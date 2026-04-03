use std::{
    collections::{HashMap, HashSet},
    hash::Hash,
};

#[derive(Debug, PartialEq, Eq, Hash, Clone, Copy)]
struct Vector {
    x: i32,
    y: i32,
}

impl Vector {
    fn new(x: i32, y: i32) -> Vector {
        Vector { x, y }
    }
}

fn part_1(input: &str) -> usize {
    let mut houses = HashMap::new();
    let mut cur_pos = Vector::new(0, 0);
    houses.insert(cur_pos, 1);
    for ch in input.chars() {
        match ch {
            '>' => {
                cur_pos.x += 1;
            }
            '<' => {
                cur_pos.x -= 1;
            }
            '^' => {
                cur_pos.y += 1;
            }
            'v' => {
                cur_pos.y -= 1;
            }

            _ => {}
        }
        let cnt = houses.entry(cur_pos).or_insert(1);
        *cnt += 1
    }
    // println!("{:?}", houses);
    houses.len()
}

fn part_2(input: &str) -> usize {
    let mut santa_pos = Vector::new(0, 0);
    let mut robo_santa_pos = Vector::new(0, 0);

    let mut santa_houses = HashMap::new();
    santa_houses.insert(santa_pos, 1);
    let mut robo_santa_houses = HashMap::new();
    robo_santa_houses.insert(robo_santa_pos, 1);

    let mut turn = true;

    for ch in input.chars() {
        match ch {
            '>' => {
                if turn {
                    santa_pos.x += 1;
                } else {
                    robo_santa_pos.x += 1;
                }
            }
            '<' => {
                if turn {
                    santa_pos.x -= 1;
                } else {
                    robo_santa_pos.x -= 1;
                }
            }
            '^' => {
                if turn {
                    santa_pos.y += 1;
                } else {
                    robo_santa_pos.y += 1;
                }
            }
            'v' => {
                if turn {
                    santa_pos.y -= 1;
                } else {
                    robo_santa_pos.y -= 1;
                }
            }

            _ => {}
        }

        if turn {
            let cnt = santa_houses.entry(santa_pos).or_insert(0);
            *cnt += 1
        } else {
            let cnt = robo_santa_houses.entry(robo_santa_pos).or_insert(0);
            *cnt += 1
        }
        turn = !turn;
    }

    // println!("{:?}", santa_houses);
    // println!("{:?}", robo_santa_houses);

    santa_houses
        .keys()
        .chain(robo_santa_houses.keys())
        .collect::<HashSet<_>>()
        .len()
}
pub fn run() {
    let input = include_str!("input");
    println!("part 1 => {}", part_1(&input));
    println!("part 2 => {}", part_2(&input));
}
