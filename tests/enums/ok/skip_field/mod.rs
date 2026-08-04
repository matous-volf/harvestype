mod source;

use source::{FixedWords, FixedWordsFields};
use static_assertions::assert_type_eq_all;

assert_type_eq_all!(<FixedWords as FixedWordsFields>::NamedOkay, String);
assert_type_eq_all!(<FixedWords as FixedWordsFields>::UnnamedField1, u16);
