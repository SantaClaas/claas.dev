//! Reading a TOML table the same way whether it's written as `[table]` or as `{ inline }`.
//!
//! `toml_edit` only views the two forms together as `&dyn TableLike`. Copying the table into a
//! `Table` where it's read lets the checks take one concrete type instead.

use toml_edit::{Item, Table};

/// The table an item holds, in either form, or nothing when it holds something else.
pub(crate) fn read(item: &Item) -> Option<Table> {
    item.clone().into_table().ok()
}
