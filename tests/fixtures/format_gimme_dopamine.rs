use enum_format::enum_formatter;

#[enum_formatter(fmt="{:?}", fmt_alt="{:#?}")]
enum TestEnum {
    A,
}

fn main() {
    println!("{:?}", TestEnum::A);
}