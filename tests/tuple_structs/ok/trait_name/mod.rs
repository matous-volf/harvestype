mod source;

use source::{HarryPotter, TheBoyWhoLived};
use static_assertions::assert_type_eq_all;

assert_type_eq_all!(<HarryPotter as TheBoyWhoLived>::Field0, String);
assert_type_eq_all!(<HarryPotter as TheBoyWhoLived>::Field1, char);
