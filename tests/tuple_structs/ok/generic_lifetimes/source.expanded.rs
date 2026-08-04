use harvestype::FieldTypes;
#[allow(dead_code)]
pub struct CombineHarvester<'crop, 'header_width>(&'crop str, u32, &'header_width f32);
pub trait CombineHarvesterFields {
    type Field0;
    type Field1;
    type Field2;
}
impl<'crop, 'header_width> CombineHarvesterFields
for CombineHarvester<'crop, 'header_width> {
    type Field0 = &'crop str;
    type Field1 = u32;
    type Field2 = &'header_width f32;
}
