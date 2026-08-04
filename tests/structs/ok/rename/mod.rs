mod source;

use source::{FixedWords, FixedWordsFields};
use static_assertions::assert_type_eq_all;

assert_type_eq_all!(<FixedWords as FixedWordsFields>::BornEarly, bool);
assert_type_eq_all!(<FixedWords as FixedWordsFields>::Okay, String);
assert_type_eq_all!(<FixedWords as FixedWordsFields>::Borrow, u8);
