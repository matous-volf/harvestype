use harvestype::FieldTypes;

#[derive(FieldTypes)]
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
