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
> where
    T: PartialEq<Developer>,
{
    title: &'title str,
    release_year: u16,
    developer: &'dev Developer,
    level_count: u32,
    #[harvestype(skip)]
    // Could we replace this with something "type-safe" like harvestype(exposure = Exposure::Rename)? That could (would it??? if not, then exposure(...) would definitely)
    // catch duplicates and thus disallow both skip and rename. I guess to do this, we would need to implement Parse on Exposure? But in the end, this is probably too verbose anyway.
    secret_key: T,
    #[harvestype(rename(ThemeColor))]
    theme_colour: String,
    players: [bool; PLAYER_COUNT],
}
