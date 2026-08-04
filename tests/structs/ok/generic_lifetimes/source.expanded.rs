use harvestype::FieldTypes;
#[allow(dead_code)]
pub struct CombineHarvester<'crop, 'header_width> {
    crop: &'crop str,
    capacity_litres: u32,
    header_width_meters: &'header_width f32,
}
pub trait CombineHarvesterFields {
    type Crop;
    type CapacityLitres;
    type HeaderWidthMeters;
}
impl<'crop, 'header_width> CombineHarvesterFields
for CombineHarvester<'crop, 'header_width> {
    type Crop = &'crop str;
    type CapacityLitres = u32;
    type HeaderWidthMeters = &'header_width f32;
}
