#![allow(dead_code)]

use harvestype::FieldTypes;

#[derive(FieldTypes)]
#[harvestype(trait_visibility(pub))]
struct World;

#[derive(FieldTypes)]
#[harvestype(trait_visibility(pub(crate)))]
struct Crate;

#[derive(FieldTypes)]
#[harvestype(trait_visibility(pub(super)))]
struct Super;

#[derive(FieldTypes)]
#[harvestype(trait_visibility(pub(self)))]
struct Myself;

#[derive(FieldTypes)]
#[harvestype(trait_visibility(pub(in crate::structs)))]
struct Specific;

#[derive(FieldTypes)]
#[harvestype(trait_visibility())]
pub struct Noone;

#[derive(FieldTypes)]
pub struct WorldImplicit;

#[derive(FieldTypes)]
pub(crate) struct CrateImplicit;

#[derive(FieldTypes)]
pub(in crate::structs) struct SpecificImplicit;

#[derive(FieldTypes)]
struct NooneImplicit;
