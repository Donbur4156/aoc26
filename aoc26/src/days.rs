macro_rules! export_days {
    ($( $num:expr => $module:ident ),* $(,)?) => {
        $( mod $module; )*

        pub fn run(day: u8) {
            match day {
                $( 
                    $num => {
                        let path = format!("inputs/{}.txt", stringify!($module));
                        let input = std::fs::read_to_string(&path)
                            .unwrap_or_else(|_| panic!("Konnte '{}' nicht lesen!", path));
                        $module::run(&input);
                    }
                )*
                _ => println!("Tag {} noch nicht implementiert!", day),
            }
        }
    };
}

export_days!(
    1 => day_01,
    2 => day_02,
    3 => day_03,
    4 => day_04,
    5 => day_05,
    6 => day_06,
);