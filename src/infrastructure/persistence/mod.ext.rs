// This directory's extension (hand-written; ADR-0031). The generated mod.rs (lib.rs for
// src/) pulls it in with include!, so its lines resolve against this directory.

// The hand-owned files of this layer (user_owned in metaphor.codegen.yaml): the generated
// index declares nothing for them, so they are declared here.
mod attribute_repository;
mod attribute_value_repository;
mod brand_repository;
mod item_group_repository;
mod item_repository;
mod item_variant_repository;
mod uom_conversion_repository;
mod uom_repository;

pub use attribute_repository::AttributeRepository;
pub use attribute_value_repository::AttributeValueRepository;
pub use brand_repository::BrandRepository;
pub use item_group_repository::ItemGroupRepository;
pub use item_repository::ItemRepository;
pub use item_variant_repository::ItemVariantRepository;
pub use uom_conversion_repository::UomConversionRepository;
pub use uom_repository::UomRepository;

// The hand-written catalog SQL's parameter/projection types. Every repository listed here is
// declared `user_owned` in metaphor.codegen.yaml — see catalog_write_service.rs, which orchestrates
// them.
pub use attribute_repository::NewAttributeRow;
pub use attribute_value_repository::{AttributeValueResolveRow, NewAttributeValueRow};
pub use brand_repository::NewBrandRow;
pub use item_repository::{ItemHit, NewItemRow};
pub use item_group_repository::NewItemGroupRow;
pub use item_variant_repository::NewItemVariantRow;
pub use uom_repository::NewUomRow;
