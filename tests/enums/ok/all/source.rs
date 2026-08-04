use harvestype::FieldTypes;

#[derive(FieldTypes)]
#[harvestype(trait_name(HarvestedFields), trait_visibility(pub(super)))]
#[allow(dead_code)]
pub enum Videogame<
    'title,
    'dev,
    T,
    const IS_PLATFORMER: bool,
    Developer: for<'s> From<&'s str>,
    const PLAYER_COUNT: usize,
> where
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
        #[harvestype(skip)] String,
        #[harvestype(rename(CoinCount))] i32,
        bool,
    ),
    KingdomTwoCrowns(
        #[harvestype(skip)] String,
        #[harvestype(rename(CoinCount))] i32,
        bool,
    ),
    #[harvestype(skip)]
    KingdomRush {
        enemies: [String; 4],
        controls: u8,
    },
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
