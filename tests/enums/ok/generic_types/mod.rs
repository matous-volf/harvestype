mod source;

use source::{TractorWheel, TractorWheelFields};
use static_assertions::assert_type_eq_all;

assert_type_eq_all!(
    <TractorWheel<&str, u32, String> as TractorWheelFields>::SmallInner,
    &str
);
assert_type_eq_all!(
    <TractorWheel<&str, u32, String> as TractorWheelFields>::SmallIsDamaged,
    i8,
);
assert_type_eq_all!(
    <TractorWheel<&str, u32, String> as TractorWheelFields>::SmallScrews,
    usize
);
assert_type_eq_all!(
    <TractorWheel<&str, u32, String> as TractorWheelFields>::SmallRubber,
    String
);
assert_type_eq_all!(
    <TractorWheel<&str, u32, String> as TractorWheelFields>::LargeInner,
    &str
);
assert_type_eq_all!(
    <TractorWheel<&str, u32, String> as TractorWheelFields>::LargeTire,
    String
);
assert_type_eq_all!(
    <TractorWheel<&str, u32, String> as TractorWheelFields>::LargeIsDamaged,
    bool
);
assert_type_eq_all!(
    <TractorWheel<&str, u32, String> as TractorWheelFields>::LargeSize,
    u32
);
