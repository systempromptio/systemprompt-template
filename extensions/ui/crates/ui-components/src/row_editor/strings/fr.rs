//! The words in French.

use super::RowWords;

#[must_use]
pub(super) const fn text(key: RowWords) -> &'static str {
    match key {
        RowWords::Add => "Ajouter",
        RowWords::AddServer => "Ajouter un serveur",
        RowWords::AddVariable => "Ajouter une variable",
        RowWords::Item => "Élément {{number}}",
        RowWords::ServerName => "Nom du serveur {{number}}",
        RowWords::ServerUrl => "Adresse du serveur {{number}}",
        RowWords::VariableName => "Nom de la variable {{number}}",
        RowWords::VariableValue => "Valeur de la variable {{number}}",
        RowWords::Remove => "Retirer la ligne {{number}}",
        RowWords::Repeated => "Une autre ligne porte ce nom ; donnez à chacune son propre nom",
        RowWords::Full => "Jusqu'à {{max}} lignes ; retirez-en une pour en ajouter une autre",
        RowWords::EmptyList => "Aucun élément pour l'instant",
        RowWords::EmptyServers => "Aucun serveur pour l'instant",
        RowWords::EmptyVariables => "Aucune variable pour l'instant",
    }
}
