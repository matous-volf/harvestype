mod source;

use source::{HarvestedFields, Videogame};
use static_assertions::assert_type_eq_all;

assert_type_eq_all!(
    <Videogame<'static, '_, String, true, String, 3> as HarvestedFields>::Field0,
    &'static str
);
assert_type_eq_all!(
    <Videogame<'static, '_, String, true, String, 3> as HarvestedFields>::Field1,
    u16
);
assert_type_eq_all!(
    <Videogame<'static, '_, String, true, String, 3> as HarvestedFields>::Field2,
    &String
);
assert_type_eq_all!(
    <Videogame<'static, '_, String, true, String, 3> as HarvestedFields>::Field3,
    u32
);
assert_type_eq_all!(
    <Videogame<'static, '_, String, true, String, 3> as HarvestedFields>::ThemeColor,
    String
);
assert_type_eq_all!(
    <Videogame<'static, '_, String, true, String, 3> as HarvestedFields>::Field6,
    [bool; 3]
);
