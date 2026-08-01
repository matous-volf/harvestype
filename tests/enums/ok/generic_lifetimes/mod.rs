mod source;

use source::{CombineHarvester, CombineHarvesterFields};
use static_assertions::assert_type_eq_all;

assert_type_eq_all!(
    <CombineHarvester<'static, '_> as CombineHarvesterFields>::ReadyCrop,
    &'static str
);
assert_type_eq_all!(
    <CombineHarvester<'static, '_> as CombineHarvesterFields>::ReadyCapacityLitres,
    u32
);
assert_type_eq_all!(
    <CombineHarvester<'static, '_> as CombineHarvesterFields>::ReadyHeaderWidthMeters,
    &f32
);
assert_type_eq_all!(
    <CombineHarvester<'static, '_> as CombineHarvesterFields>::BrokenField0,
    String
);
assert_type_eq_all!(
    <CombineHarvester<'static, '_> as CombineHarvesterFields>::BrokenField1,
    &str
);
