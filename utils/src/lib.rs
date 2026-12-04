mod input;
mod runner;

pub use input::read_input;
pub use runner::run_part;

#[macro_export]
macro_rules! solution {
    ($day:literal) => {
        pub const DAY: u8 = $day;
        fn main() {
            println!("# Day {DAY}");
            let input = $crate::read_input(env!("CARGO_MANIFEST_DIR"), DAY);

            $crate::run_part(1, part1, &input);
            $crate::run_part(2, part2, &input);
        }
    };
}
