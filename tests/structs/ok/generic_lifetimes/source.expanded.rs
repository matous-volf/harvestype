use harvestype::FieldTypes;
#[allow(dead_code)]
pub struct CombineHarvester<'crop, 'header_width> {
    crop: &'crop str,
    capacity_litres: u32,
    header_width_meters: &'header_width f32,
}
///A helper trait for exposing the types of `CombineHarvester`'s fields. See the [docs of Harvestype](https://docs.rs/harvestype/latest/harvestype) for details.
pub trait CombineHarvesterFields {
    ///The type of the `crop` field.
    type Crop;
    ///The type of the `capacity_litres` field.
    type CapacityLitres;
    ///The type of the `header_width_meters` field.
    type HeaderWidthMeters;
}
impl<'crop, 'header_width> CombineHarvesterFields
for CombineHarvester<'crop, 'header_width> {
    type Crop = &'crop str;
    type CapacityLitres = u32;
    type HeaderWidthMeters = &'header_width f32;
}
