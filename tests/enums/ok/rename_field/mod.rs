mod source;

use source::{FixedWords, FixedWordsFields};
use static_assertions::assert_type_eq_all;

assert_type_eq_all!(<FixedWords as FixedWordsFields>::NamedBornEarly, bool);
assert_type_eq_all!(<FixedWords as FixedWordsFields>::NamedOkay, String);
assert_type_eq_all!(<FixedWords as FixedWordsFields>::NamedBorrow, u8);
assert_type_eq_all!(<FixedWords as FixedWordsFields>::UnnamedFirst, u16);
assert_type_eq_all!(<FixedWords as FixedWordsFields>::UnnamedField1, u16);
assert_type_eq_all!(
    <FixedWords as FixedWordsFields>::UnnamedLastNotLeast,
    String
);
