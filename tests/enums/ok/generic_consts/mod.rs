mod source;

use source::{TheNeverhoodCharacters, TheNeverhoodCharactersFields};
use static_assertions::assert_type_eq_all;

assert_type_eq_all!(
    <TheNeverhoodCharacters<3, -8> as TheNeverhoodCharactersFields>::KlaymenClay,
    [bool; 3]
);
assert_type_eq_all!(
    <TheNeverhoodCharacters<3, -8> as TheNeverhoodCharactersFields>::KlaymenMind,
    i128
);
assert_type_eq_all!(
    <TheNeverhoodCharacters<3, -8> as TheNeverhoodCharactersFields>::HoborgField0,
    i16
);
