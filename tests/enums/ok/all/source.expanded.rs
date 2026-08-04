use harvestype::FieldTypes;
#[harvestype(trait_name(HarvestedFields), trait_visibility(pub(super)))]
#[allow(dead_code)]
pub enum Videogame<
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
    #[harvestype(rename(BachAVrah))]
    AlexAndDerMurder {
        title: &'title str,
        release_year: u16,
        developer: &'dev Developer,
        level_count: u32,
        #[harvestype(skip)]
        secret_key: T,
        #[harvestype(rename(ThemeColor))]
        theme_colour: String,
        players: [bool; PLAYER_COUNT],
    },
    #[harvestype(skip)]
    FarmingSimulator(
        #[harvestype(skip)]
        String,
        #[harvestype(rename(CoinCount))]
        i32,
        bool,
    ),
    KingdomTwoCrowns(
        #[harvestype(skip)]
        String,
        #[harvestype(rename(CoinCount))]
        i32,
        bool,
    ),
    #[harvestype(skip)]
    KingdomRush { enemies: [String; 4], controls: u8 },
    GiantsAndDwarves,
    NaNozky {
        #[harvestype(skip)]
        invisible: bool,
        developer: &'dev Developer,
        #[harvestype(rename(Name))]
        title: &'title str,
        controls: u8,
        level_count: String,
    },
}
pub(super) trait HarvestedFields {
    type BachAVrahTitle;
    type BachAVrahReleaseYear;
    type BachAVrahDeveloper;
    type BachAVrahLevelCount;
    type BachAVrahThemeColor;
    type BachAVrahPlayers;
    type KingdomTwoCrownsCoinCount;
    type KingdomTwoCrownsField2;
    type NaNozkyDeveloper;
    type NaNozkyName;
    type NaNozkyControls;
    type NaNozkyLevelCount;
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
    type BachAVrahTitle = &'title str;
    type BachAVrahReleaseYear = u16;
    type BachAVrahDeveloper = &'dev Developer;
    type BachAVrahLevelCount = u32;
    type BachAVrahThemeColor = String;
    type BachAVrahPlayers = [bool; PLAYER_COUNT];
    type KingdomTwoCrownsCoinCount = i32;
    type KingdomTwoCrownsField2 = bool;
    type NaNozkyDeveloper = &'dev Developer;
    type NaNozkyName = &'title str;
    type NaNozkyControls = u8;
    type NaNozkyLevelCount = String;
}
