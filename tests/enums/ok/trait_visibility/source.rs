#![allow(dead_code)]

use harvestype::FieldTypes;

#[derive(FieldTypes)]
#[harvestype(trait_visibility(pub))]
enum World {}

#[derive(FieldTypes)]
#[harvestype(trait_visibility(pub(crate)))]
enum Crate {}

#[derive(FieldTypes)]
#[harvestype(trait_visibility(pub(super)))]
enum Super {}

#[derive(FieldTypes)]
#[harvestype(trait_visibility(pub(self)))]
enum Myself {}

#[derive(FieldTypes)]
#[harvestype(trait_visibility(pub(in crate::enums)))]
enum Specific {}

#[derive(FieldTypes)]
#[harvestype(trait_visibility())]
pub enum Noone {}

#[derive(FieldTypes)]
pub enum WorldImplicit {}

#[derive(FieldTypes)]
pub(crate) enum CrateImplicit {}

#[derive(FieldTypes)]
pub(in crate::enums) enum SpecificImplicit {}

#[derive(FieldTypes)]
enum NooneImplicit {}
