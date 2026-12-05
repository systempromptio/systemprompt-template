//! The words in Spanish.

use super::ImageWords;

#[must_use]
pub(super) const fn text(key: ImageWords) -> &'static str {
    match key {
        ImageWords::Loading => "Cargando imagen",
        ImageWords::Failed => "No se pudo cargar la imagen",
        ImageWords::Withheld => "Aquí aún no se muestran imágenes",
    }
}
