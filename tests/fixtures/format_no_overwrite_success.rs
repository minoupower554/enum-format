use enum_format::enum_formatter;

#[enum_formatter(fmt="{:?}", fmt_alt="{:#?}")]
enum TestEnum {
    A,
    B(bool),
    C { x: bool, y: bool },
}

fn main() {
    println!("{:?}", TestEnum::A);
}