use harvestype::FieldTypes;

#[derive(FieldTypes)]
#[allow(dead_code)]
pub struct CombineHarvester<'crop, 'header_width> {
    crop: &'crop str,
    capacity_litres: u32,
    header_width_meters: &'header_width f32,
}
