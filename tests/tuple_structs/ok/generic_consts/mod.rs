mod source;

use source::{TheNeverhood, TheNeverhoodFields};
use static_assertions::assert_type_eq_all;

assert_type_eq_all!(
    <TheNeverhood<3, -8> as TheNeverhoodFields>::Field0,
    [bool; 3]
);
assert_type_eq_all!(<TheNeverhood<3, -8> as TheNeverhoodFields>::Field1, String);
assert_type_eq_all!(<TheNeverhood<3, -8> as TheNeverhoodFields>::Field2, i128);
