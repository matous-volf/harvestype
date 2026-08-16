#![allow(dead_code)]
use harvestype::FieldTypes;
#[harvestype(trait_visibility(pub))]
enum World {}
///A helper trait for exposing the types of `World`'s fields. See the [docs of Harvestype](https://docs.rs/harvestype/latest/harvestype) for details.
pub trait WorldFields {}
impl WorldFields for World {}
#[harvestype(trait_visibility(pub(crate)))]
enum Crate {}
///A helper trait for exposing the types of `Crate`'s fields. See the [docs of Harvestype](https://docs.rs/harvestype/latest/harvestype) for details.
pub(crate) trait CrateFields {}
impl CrateFields for Crate {}
#[harvestype(trait_visibility(pub(super)))]
enum Super {}
///A helper trait for exposing the types of `Super`'s fields. See the [docs of Harvestype](https://docs.rs/harvestype/latest/harvestype) for details.
pub(super) trait SuperFields {}
impl SuperFields for Super {}
#[harvestype(trait_visibility(pub(self)))]
enum Myself {}
///A helper trait for exposing the types of `Myself`'s fields. See the [docs of Harvestype](https://docs.rs/harvestype/latest/harvestype) for details.
pub(self) trait MyselfFields {}
impl MyselfFields for Myself {}
#[harvestype(trait_visibility(pub(in crate::enums)))]
enum Specific {}
///A helper trait for exposing the types of `Specific`'s fields. See the [docs of Harvestype](https://docs.rs/harvestype/latest/harvestype) for details.
pub(in crate::enums) trait SpecificFields {}
impl SpecificFields for Specific {}
#[harvestype(trait_visibility())]
pub enum Noone {}
///A helper trait for exposing the types of `Noone`'s fields. See the [docs of Harvestype](https://docs.rs/harvestype/latest/harvestype) for details.
trait NooneFields {}
impl NooneFields for Noone {}
pub enum WorldImplicit {}
///A helper trait for exposing the types of `WorldImplicit`'s fields. See the [docs of Harvestype](https://docs.rs/harvestype/latest/harvestype) for details.
pub trait WorldImplicitFields {}
impl WorldImplicitFields for WorldImplicit {}
pub(crate) enum CrateImplicit {}
///A helper trait for exposing the types of `CrateImplicit`'s fields. See the [docs of Harvestype](https://docs.rs/harvestype/latest/harvestype) for details.
pub(crate) trait CrateImplicitFields {}
impl CrateImplicitFields for CrateImplicit {}
pub(in crate::enums) enum SpecificImplicit {}
///A helper trait for exposing the types of `SpecificImplicit`'s fields. See the [docs of Harvestype](https://docs.rs/harvestype/latest/harvestype) for details.
pub(in crate::enums) trait SpecificImplicitFields {}
impl SpecificImplicitFields for SpecificImplicit {}
enum NooneImplicit {}
///A helper trait for exposing the types of `NooneImplicit`'s fields. See the [docs of Harvestype](https://docs.rs/harvestype/latest/harvestype) for details.
trait NooneImplicitFields {}
impl NooneImplicitFields for NooneImplicit {}
