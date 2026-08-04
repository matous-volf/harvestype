mod source;

use source::{FixedWords, FixedWordsFields};
use static_assertions::assert_type_eq_all;

assert_type_eq_all!(<FixedWords as FixedWordsFields>::SameField0, u16);
assert_type_eq_all!(<FixedWords as FixedWordsFields>::UnchangedOld, bool);
assert_type_eq_all!(<FixedWords as FixedWordsFields>::UnchangedOkay, u8);
