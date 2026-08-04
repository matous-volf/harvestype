use harvestype::FieldTypes;
#[allow(dead_code)]
pub enum CombineHarvester<'crop, 'header_width> {
    Ready {
        crop: &'crop str,
        capacity_litres: u32,
        header_width_meters: &'header_width f32,
    },
    None,
    Broken(String, &'header_width str),
}
pub trait CombineHarvesterFields {
    type ReadyCrop;
    type ReadyCapacityLitres;
    type ReadyHeaderWidthMeters;
    type BrokenField0;
    type BrokenField1;
}
impl<'crop, 'header_width> CombineHarvesterFields
for CombineHarvester<'crop, 'header_width> {
    type ReadyCrop = &'crop str;
    type ReadyCapacityLitres = u32;
    type ReadyHeaderWidthMeters = &'header_width f32;
    type BrokenField0 = String;
    type BrokenField1 = &'header_width str;
}
