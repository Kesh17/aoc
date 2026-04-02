mod y2015;

pub fn run(day: &u32, year: &u32) {
    match year {
        2015 => y2015::run(&day),
        _ => (),
    }
}
