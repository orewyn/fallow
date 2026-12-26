//! The plugin `fallow:recipe-book`, which this package and `plugins/fallow` compile.
//! It holds no rules yet.

/// The plugin of the part.
#[orewyn::plugin(id = "fallow:recipe-book")]
pub(crate) struct RecipeBook;

#[orewyn::handlers(id = "fallow:recipe-book")]
impl RecipeBook {}
