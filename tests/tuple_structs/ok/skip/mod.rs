mod source;

use source::{PoohLunch, PoohLunchFields};
use static_assertions::assert_type_eq_all;

assert_type_eq_all!(<PoohLunch as PoohLunchFields>::Field1, String);
