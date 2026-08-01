mod source;

use source::{HarvestedFields, Videogame};
use static_assertions::assert_type_eq_all;

assert_type_eq_all!(
    <Videogame<'static, '_, String, true, String, 3> as HarvestedFields>::BachAVrahTitle,
    &'static str
);
assert_type_eq_all!(
    <Videogame<'static, '_, String, true, String, 3> as HarvestedFields>::BachAVrahReleaseYear,
    u16
);
assert_type_eq_all!(
    <Videogame<'static, '_, String, true, String, 3> as HarvestedFields>::BachAVrahDeveloper,
    &String
);
assert_type_eq_all!(
    <Videogame<'static, '_, String, true, String, 3> as HarvestedFields>::BachAVrahLevelCount,
    u32
);
assert_type_eq_all!(
    <Videogame<'static, '_, String, true, String, 3> as HarvestedFields>::BachAVrahThemeColor,
    String
);
assert_type_eq_all!(
    <Videogame<'static, '_, String, true, String, 3> as HarvestedFields>::BachAVrahPlayers,
    [bool; 3]
);
assert_type_eq_all!(
    <Videogame<'static, '_, String, true, String, 3> as HarvestedFields>::KingdomTwoCrownsField2,
    bool
);
assert_type_eq_all!(
    <Videogame<'static, '_, String, true, String, 3> as HarvestedFields>::KingdomTwoCrownsCoinCount,
    i32
);
assert_type_eq_all!(
    <Videogame<'static, '_, String, true, String, 3> as HarvestedFields>::NaNozkyDeveloper,
    &String
);
assert_type_eq_all!(
    <Videogame<'static, '_, String, true, String, 3> as HarvestedFields>::NaNozkyName,
    &'static str,
);
assert_type_eq_all!(
    <Videogame<'static, '_, String, true, String, 3> as HarvestedFields>::NaNozkyControls,
    u8
);
assert_type_eq_all!(
    <Videogame<'static, '_, String, true, String, 3> as HarvestedFields>::NaNozkyLevelCount,
    String
);
