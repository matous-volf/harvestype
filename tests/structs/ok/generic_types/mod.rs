mod source;

use source::{TractorWheel, TractorWheelFields};
use static_assertions::assert_type_eq_all;

assert_type_eq_all!(
    <TractorWheel<&str, u32, String> as TractorWheelFields>::Inner,
    &str
);
assert_type_eq_all!(
    <TractorWheel<&str, u32, String> as TractorWheelFields>::Tire,
    String
);
assert_type_eq_all!(
    <TractorWheel<&str, u32, String> as TractorWheelFields>::IsDamaged,
    bool
);
assert_type_eq_all!(
    <TractorWheel<&str, u32, String> as TractorWheelFields>::Size,
    u32
);
