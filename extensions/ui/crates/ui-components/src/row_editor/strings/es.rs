//! The words in Spanish.

use super::RowWords;

#[must_use]
pub(super) const fn text(key: RowWords) -> &'static str {
    match key {
        RowWords::Add => "Añadir",
        RowWords::AddServer => "Añadir servidor",
        RowWords::AddVariable => "Añadir variable",
        RowWords::Item => "Elemento {{number}}",
        RowWords::ServerName => "Nombre del servidor {{number}}",
        RowWords::ServerUrl => "Dirección del servidor {{number}}",
        RowWords::VariableName => "Nombre de la variable {{number}}",
        RowWords::VariableValue => "Valor de la variable {{number}}",
        RowWords::Remove => "Quitar la fila {{number}}",
        RowWords::Repeated => "Otra fila tiene este nombre; dale a cada una un nombre propio",
        RowWords::Full => "Hasta {{max}} filas; quita una para añadir otra",
        RowWords::EmptyList => "Todavía no hay elementos",
        RowWords::EmptyServers => "Todavía no hay servidores",
        RowWords::EmptyVariables => "Todavía no hay variables",
    }
}
