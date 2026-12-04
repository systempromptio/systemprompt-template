//! The phone's Runs words in Spanish.

use super::PhoneRunsWords;

#[must_use]
pub(super) const fn text(key: PhoneRunsWords) -> &'static str {
    match key {
        PhoneRunsWords::Runs => "Ejecuciones",
        PhoneRunsWords::Run => "Ejecución",
        PhoneRunsWords::StartARun => "Iniciar una ejecución",
        PhoneRunsWords::ShowRuns => "Mostrar ejecuciones",
        PhoneRunsWords::All => "Todas",
        PhoneRunsWords::Active => "Activas",
        PhoneRunsWords::Finished => "Terminadas",
        PhoneRunsWords::RowLabel => {
            "{{title}}, {{state}}, {{mode}} por {{agent}}, actualizada {{when}}"
        },
        PhoneRunsWords::RowWaiting => ", {{count}} esperando aprobación",
        PhoneRunsWords::StartedTitle => "La ejecución comenzó",
        PhoneRunsWords::StartedBody => {
            "Se ejecuta en la instancia; su registro se transmite a medida que avanza."
        },
        PhoneRunsWords::OpenRun => "Abrir la ejecución",
        PhoneRunsWords::NoRuns => "Todavía no hay ejecuciones.",
        PhoneRunsWords::RunsAppear => {
            "Las ejecuciones iniciadas aquí, en la instancia o desde el escritorio aparecen aquí."
        },
        PhoneRunsWords::NoMatch => "Ninguna ejecución coincide con este filtro.",
        PhoneRunsWords::ChooseAll => "Elige Todas para ver todas las ejecuciones.",
        PhoneRunsWords::WhatRuns => "ejecuciones",
        PhoneRunsWords::ShowOlder => "Mostrar ejecuciones anteriores",
        PhoneRunsWords::EventLabel => "{{kind}}: {{text}} a las {{when}}",
        PhoneRunsWords::Refused => "La instancia lo rechazó",
        PhoneRunsWords::HasFinished => "Esta ejecución ha terminado.",
        PhoneRunsWords::Steer => "Dirigir la ejecución",
        PhoneRunsWords::SteerHint => "Dile al agente qué hacer a continuación",
        PhoneRunsWords::Send => "Enviar",
        PhoneRunsWords::StopHeading => "Detener la ejecución",
        PhoneRunsWords::CancelAsk => "¿Cancelar esta ejecución?",
        PhoneRunsWords::CancelBody => "El agente se detiene donde está.",
        PhoneRunsWords::CancelNext => {
            "Pulsa Cancelar ejecución de nuevo para detenerla, o Atrás para que siga."
        },
        PhoneRunsWords::CancelRun => "Cancelar ejecución",
        PhoneRunsWords::Cancelling => "Cancelando la ejecución",
        PhoneRunsWords::HeaderLabel => "{{mode}} por {{agent}}, {{state}}. Iniciada {{when}}.",
        PhoneRunsWords::ModeBy => "{{mode}} por {{agent}}",
        PhoneRunsWords::WhatOutputs => "resultados",
        PhoneRunsWords::NoOutputs => "Todavía no hay resultados.",
        PhoneRunsWords::OutputsAppear => "Lo que devuelve la ejecución aparece aquí.",
        PhoneRunsWords::Outputs => "Resultados",
        PhoneRunsWords::WhatRun => "la ejecución",
        PhoneRunsWords::NothingYet => "Todavía no ha pasado nada.",
        PhoneRunsWords::EventsAppear => {
            "Los eventos aparecen aquí a medida que la ejecución los transmite."
        },
        PhoneRunsWords::Log => "Registro",
        PhoneRunsWords::AddressFault => {
            "Quita el nombre de usuario o la contraseña de la dirección. Una ejecución nunca lleva datos de inicio de sesión."
        },
        PhoneRunsWords::ModeRemote => "Modo: remoto, en la instancia",
        PhoneRunsWords::Unavailable => "No disponible",
        PhoneRunsWords::ModeUnavailable => "Modo: remoto, no disponible. {{why}}",
        PhoneRunsWords::Mode => "Modo",
        PhoneRunsWords::StartRefused => "La instancia rechazó la ejecución",
        PhoneRunsWords::StartRun => "Iniciar ejecución",
        PhoneRunsWords::Agent => "Agente",
        PhoneRunsWords::Prompt => "Instrucción",
        PhoneRunsWords::PromptHint => "¿Qué debe hacer el agente?",
        PhoneRunsWords::Repository => "Repositorio",
        PhoneRunsWords::RepositoryHint => "Opcional. La ejecución lo descarga primero.",
        PhoneRunsWords::BranchOrTag => "Rama o etiqueta",
        PhoneRunsWords::WhatAgents => "agentes",
        PhoneRunsWords::NoAgent => "No hay ningún agente disponible.",
        PhoneRunsWords::AgentsAppear => "Los agentes que ofrece la instancia aparecen aquí.",
    }
}
