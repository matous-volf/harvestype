#![allow(dead_code)]
use harvestype::FieldTypes;
#[harvestype(trait_visibility(pub))]
enum World {}
pub trait WorldFields {}
impl WorldFields for World {}
#[harvestype(trait_visibility(pub(crate)))]
enum Crate {}
pub(crate) trait CrateFields {}
impl CrateFields for Crate {}
#[harvestype(trait_visibility(pub(super)))]
enum Super {}
pub(super) trait SuperFields {}
impl SuperFields for Super {}
#[harvestype(trait_visibility(pub(self)))]
enum Myself {}
pub(self) trait MyselfFields {}
impl MyselfFields for Myself {}
#[harvestype(trait_visibility(pub(in crate::enums)))]
enum Specific {}
pub(in crate::enums) trait SpecificFields {}
impl SpecificFields for Specific {}
#[harvestype(trait_visibility())]
pub enum Noone {}
trait NooneFields {}
impl NooneFields for Noone {}
pub enum WorldImplicit {}
pub trait WorldImplicitFields {}
impl WorldImplicitFields for WorldImplicit {}
pub(crate) enum CrateImplicit {}
pub(crate) trait CrateImplicitFields {}
impl CrateImplicitFields for CrateImplicit {}
pub(in crate::enums) enum SpecificImplicit {}
pub(in crate::enums) trait SpecificImplicitFields {}
impl SpecificImplicitFields for SpecificImplicit {}
enum NooneImplicit {}
trait NooneImplicitFields {}
impl NooneImplicitFields for NooneImplicit {}
