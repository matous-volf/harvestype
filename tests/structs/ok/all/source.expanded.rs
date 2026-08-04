use harvestype::FieldTypes;
#[harvestype(trait_name(HarvestedFields), trait_visibility(pub(super)))]
#[allow(dead_code)]
pub struct Videogame<
    'title,
    'dev,
    T,
    const IS_PLATFORMER: bool,
    Developer: for<'s> From<&'s str>,
    const PLAYER_COUNT: usize,
>
where
    T: PartialEq<Developer>,
{
    title: &'title str,
    release_year: u16,
    developer: &'dev Developer,
    level_count: u32,
    #[harvestype(skip)]
    secret_key: T,
    #[harvestype(rename(ThemeColor))]
    theme_colour: String,
    players: [bool; PLAYER_COUNT],
}
pub(super) trait HarvestedFields {
    type Title;
    type ReleaseYear;
    type Developer;
    type LevelCount;
    type ThemeColor;
    type Players;
}
impl<
    'title,
    'dev,
    T,
    const IS_PLATFORMER: bool,
    Developer: for<'s> From<&'s str>,
    const PLAYER_COUNT: usize,
> HarvestedFields for Videogame<'title, 'dev, T, IS_PLATFORMER, Developer, PLAYER_COUNT>
where
    T: PartialEq<Developer>,
{
    type Title = &'title str;
    type ReleaseYear = u16;
    type Developer = &'dev Developer;
    type LevelCount = u32;
    type ThemeColor = String;
    type Players = [bool; PLAYER_COUNT];
}
