use harvestype::FieldTypes;

#[derive(FieldTypes)]
#[harvestype(trait_name(HarvestedFields), trait_visibility(pub(super)))]
#[allow(dead_code)]
pub struct Videogame<
    'title,
    'dev,
    T,
    const IS_PLATFORMER: bool,
    Developer: for<'s> From<&'s str>,
    const PLAYER_COUNT: usize,
>(
    &'title str,
    u16,
    &'dev Developer,
    u32,
    #[harvestype(skip)] T,
    #[harvestype(rename(ThemeColor))] String,
    [bool; PLAYER_COUNT],
)
where
    T: PartialEq<Developer>;
