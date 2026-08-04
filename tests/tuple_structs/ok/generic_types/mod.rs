mod source;

use source::{TractorWheel, TractorWheelFields};
use static_assertions::assert_type_eq_all;

assert_type_eq_all!(
    <TractorWheel<&str, u32, String> as TractorWheelFields>::Field0,
    &str
);
assert_type_eq_all!(
    <TractorWheel<&str, u32, String> as TractorWheelFields>::Field1,
    String
);
assert_type_eq_all!(
    <TractorWheel<&str, u32, String> as TractorWheelFields>::Field2,
    bool
);
assert_type_eq_all!(
    <TractorWheel<&str, u32, String> as TractorWheelFields>::Field3,
    u32
);
