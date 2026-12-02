//! The words in English.

use super::RowWords;

#[must_use]
pub(super) const fn text(key: RowWords) -> &'static str {
    match key {
        RowWords::Add => "Add",
        RowWords::AddServer => "Add server",
        RowWords::AddVariable => "Add variable",
        RowWords::Item => "Item {{number}}",
        RowWords::ServerName => "Server {{number}} name",
        RowWords::ServerUrl => "Server {{number}} address",
        RowWords::VariableName => "Variable {{number}} name",
        RowWords::VariableValue => "Variable {{number}} value",
        RowWords::Remove => "Remove row {{number}}",
        RowWords::Repeated => "Another row has this name; give each a name of its own",
        RowWords::Full => "Up to {{max}} rows; remove one to add another",
        RowWords::EmptyList => "No items yet",
        RowWords::EmptyServers => "No servers yet",
        RowWords::EmptyVariables => "No variables yet",
    }
}
