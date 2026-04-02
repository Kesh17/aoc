mod d01;
mod d02;

pub fn run(day: &u32) {
    match day {
        1 => d01::run(),
        2 => d02::run(),
        _ => (),
    }
}
