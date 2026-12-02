//! The words in Dutch.

use super::RowWords;

#[must_use]
pub(super) const fn text(key: RowWords) -> &'static str {
    match key {
        RowWords::Add => "Toevoegen",
        RowWords::AddServer => "Server toevoegen",
        RowWords::AddVariable => "Variabele toevoegen",
        RowWords::Item => "Item {{number}}",
        RowWords::ServerName => "Naam van server {{number}}",
        RowWords::ServerUrl => "Adres van server {{number}}",
        RowWords::VariableName => "Naam van variabele {{number}}",
        RowWords::VariableValue => "Waarde van variabele {{number}}",
        RowWords::Remove => "Rij {{number}} verwijderen",
        RowWords::Repeated => "Een andere rij heeft deze naam; geef elke rij een eigen naam",
        RowWords::Full => "Tot {{max}} rijen; verwijder er een om een nieuwe toe te voegen",
        RowWords::EmptyList => "Nog geen items",
        RowWords::EmptyServers => "Nog geen servers",
        RowWords::EmptyVariables => "Nog geen variabelen",
    }
}
