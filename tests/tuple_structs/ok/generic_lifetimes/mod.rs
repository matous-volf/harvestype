mod source;

use source::{CombineHarvester, CombineHarvesterFields};
use static_assertions::assert_type_eq_all;

assert_type_eq_all!(
    <CombineHarvester<'static, '_> as CombineHarvesterFields>::Field0,
    &'static str
);
assert_type_eq_all!(
    <CombineHarvester<'static, '_> as CombineHarvesterFields>::Field1,
    u32
);
assert_type_eq_all!(
    <CombineHarvester<'static, '_> as CombineHarvesterFields>::Field2,
    &f32
);
