mod source;

use source::{FixedWords, FixedWordsFields};
use static_assertions::assert_type_eq_all;

assert_type_eq_all!(<FixedWords as FixedWordsFields>::TitledOld, bool);
assert_type_eq_all!(<FixedWords as FixedWordsFields>::TitledOkay, String);
assert_type_eq_all!(<FixedWords as FixedWordsFields>::TitledTheft, u8);
assert_type_eq_all!(<FixedWords as FixedWordsFields>::SameField0, u16);
assert_type_eq_all!(<FixedWords as FixedWordsFields>::UnchangedOld, bool);
assert_type_eq_all!(<FixedWords as FixedWordsFields>::UnchangedOkay, u8);
assert_type_eq_all!(<FixedWords as FixedWordsFields>::UntitledField0, u16);
