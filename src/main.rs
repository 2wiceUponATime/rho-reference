use lalrpop_util::lalrpop_mod;

lalrpop_mod!(grammar);

fn main() {
    println!("{:?}", grammar::NumParser::new().parse("123").unwrap());
}
