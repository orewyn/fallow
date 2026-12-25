//! The plugin `fallow:recipe-book`, which this package and `plugins/fallow` compile.
//! It holds no rule: those belong in the library.

use fallow_recipe_book as _;

/// The plugin of the part.
#[orewyn::plugin(id = "fallow:recipe-book")]
pub(crate) struct RecipeBook;

#[orewyn::handlers(id = "fallow:recipe-book")]
impl RecipeBook {}
