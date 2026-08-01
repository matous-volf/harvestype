#![allow(dead_code)]
use harvestype::FieldTypes;
#[harvestype(trait_visibility(pub))]
struct World;
pub trait WorldFields {}
impl WorldFields for World {}
#[harvestype(trait_visibility(pub(crate)))]
struct Crate;
pub(crate) trait CrateFields {}
impl CrateFields for Crate {}
#[harvestype(trait_visibility(pub(super)))]
struct Super;
pub(super) trait SuperFields {}
impl SuperFields for Super {}
#[harvestype(trait_visibility(pub(self)))]
struct Myself;
pub(self) trait MyselfFields {}
impl MyselfFields for Myself {}
#[harvestype(trait_visibility(pub(in crate::structs)))]
struct Specific;
pub(in crate::structs) trait SpecificFields {}
impl SpecificFields for Specific {}
#[harvestype(trait_visibility())]
pub struct Noone;
trait NooneFields {}
impl NooneFields for Noone {}
pub struct WorldImplicit;
pub trait WorldImplicitFields {}
impl WorldImplicitFields for WorldImplicit {}
pub(crate) struct CrateImplicit;
pub(crate) trait CrateImplicitFields {}
impl CrateImplicitFields for CrateImplicit {}
pub(in crate::structs) struct SpecificImplicit;
pub(in crate::structs) trait SpecificImplicitFields {}
impl SpecificImplicitFields for SpecificImplicit {}
struct NooneImplicit;
trait NooneImplicitFields {}
impl NooneImplicitFields for NooneImplicit {}
