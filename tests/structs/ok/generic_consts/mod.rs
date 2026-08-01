mod source;

use source::{TheNeverhood, TheNeverhoodFields};
use static_assertions::assert_type_eq_all;

assert_type_eq_all!(<TheNeverhood<3, -8> as TheNeverhoodFields>::Clay, [bool; 3]);
assert_type_eq_all!(<TheNeverhood<3, -8> as TheNeverhoodFields>::Willie, String);
assert_type_eq_all!(<TheNeverhood<3, -8> as TheNeverhoodFields>::HoborgAge, i128);
