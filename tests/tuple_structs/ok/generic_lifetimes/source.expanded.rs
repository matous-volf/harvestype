use harvestype::FieldTypes;
#[allow(dead_code)]
pub struct CombineHarvester<'crop, 'header_width>(&'crop str, u32, &'header_width f32);
///A helper trait for exposing the types of `CombineHarvester`'s fields. See the [docs of Harvestype](https://docs.rs/harvestype/latest/harvestype) for details.
pub trait CombineHarvesterFields {
    ///The type of the `0` field.
    type Field0;
    ///The type of the `1` field.
    type Field1;
    ///The type of the `2` field.
    type Field2;
}
impl<'crop, 'header_width> CombineHarvesterFields
for CombineHarvester<'crop, 'header_width> {
    type Field0 = &'crop str;
    type Field1 = u32;
    type Field2 = &'header_width f32;
}
