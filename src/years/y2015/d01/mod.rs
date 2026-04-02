fn part_1(input: impl Iterator<Item = char> + std::fmt::Debug) -> i32 {
    // println!("{:?}", input);
    input.fold(0, |cnt, x| match x {
        '(' => cnt + 1,
        ')' => cnt - 1,
        _ => cnt,
    })
}

fn part_2(input: impl Iterator<Item = char> + std::fmt::Debug) -> Option<i32> {
    // println!("{:?}", input);

    let x = input.enumerate().try_fold(0i32, |cnt, (idx, x)| {
        let cnt = match x {
            '(' => cnt + 1,
            ')' => cnt - 1,
            _ => cnt,
        };
        if cnt == -1 {
            Err((idx + 1) as i32)
        } else {
            Ok(cnt)
        }
    });
    match x {
        Ok(_) => None,
        Err(val) => Some(val),
    }
}

pub fn run() {
    let input = include_str!("input");
    println!(
        "part 1 => {} part 2 => {}",
        part_1(input.chars()),
        part_2(input.chars()).unwrap()
    );
}
