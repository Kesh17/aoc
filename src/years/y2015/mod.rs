mod d01;
mod d02;
mod d03;

pub fn run(day: &u32) {
    match day {
        1 => d01::run(),
        2 => d02::run(),
        3 => d03::run(),
        _ => (),
    }
}
