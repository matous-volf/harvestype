mod source;

use source::{HarvestedFields, Videogame};
use static_assertions::assert_type_eq_all;

assert_type_eq_all!(
    <Videogame<'static, '_, String, true, String, 3> as HarvestedFields>::Title,
    &'static str
);
assert_type_eq_all!(
    <Videogame<'static, '_, String, true, String, 3> as HarvestedFields>::ReleaseYear,
    u16
);
assert_type_eq_all!(
    <Videogame<'static, '_, String, true, String, 3> as HarvestedFields>::Developer,
    &String
);
assert_type_eq_all!(
    <Videogame<'static, '_, String, true, String, 3> as HarvestedFields>::LevelCount,
    u32
);
assert_type_eq_all!(
    <Videogame<'static, '_, String, true, String, 3> as HarvestedFields>::ThemeColor,
    String
);
assert_type_eq_all!(
    <Videogame<'static, '_, String, true, String, 3> as HarvestedFields>::Players,
    [bool; 3]
);
