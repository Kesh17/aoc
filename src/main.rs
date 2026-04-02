use std::process::ExitCode;
mod years;

fn main() -> ExitCode {
    let args = std::env::args();

    if args.len() != 3 {
        eprintln!("not enough args");
        return ExitCode::FAILURE;
    }

    let mut it = args.into_iter();
    it.next();
    let year: u32 = it.next().unwrap().parse().expect("parsing problem in year");
    let day: u32 = it.next().unwrap().parse().expect("parsing problem in day");

    // println!("{} {}", year, day);

    years::run(&day, &year);

    ExitCode::SUCCESS
}
