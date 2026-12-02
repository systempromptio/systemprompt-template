//! The words in Spanish.

use super::DateWords;

#[must_use]
pub(super) const fn text(key: DateWords) -> &'static str {
    match key {
        DateWords::Year => "Año",
        DateWords::Month => "Mes",
        DateWords::Day => "Día",
        DateWords::Hour => "Hora",
        DateWords::Minute => "Minuto",
        DateWords::Zone => "Zona horaria",
        DateWords::Said => "{{date}} a las {{time}}, {{zone}}",
        DateWords::Skipped => {
            "{{time}} no existe en {{zone}} por el cambio de hora; pasa a ser {{shifted}}"
        },
        DateWords::BeforeMin => "Elige una hora igual o posterior a {{min}}",
        DateWords::AfterMax => "Elige una hora igual o anterior a {{max}}",
        DateWords::UnknownZone => "La zona horaria «{{zone}}» no se conoce",
    }
}
