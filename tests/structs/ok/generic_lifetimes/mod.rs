mod source;

use source::{CombineHarvester, CombineHarvesterFields};
use static_assertions::assert_type_eq_all;

assert_type_eq_all!(
    <CombineHarvester<'static, '_> as CombineHarvesterFields>::Crop,
    &'static str
);
assert_type_eq_all!(
    <CombineHarvester<'static, '_> as CombineHarvesterFields>::CapacityLitres,
    u32
);
assert_type_eq_all!(
    <CombineHarvester<'static, '_> as CombineHarvesterFields>::HeaderWidthMeters,
    &f32
);
