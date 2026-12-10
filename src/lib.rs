#[macro_export]
macro_rules! load_input {
    ($day:literal) => {
        include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/inputs/", $day, ".txt"))
    };
}
