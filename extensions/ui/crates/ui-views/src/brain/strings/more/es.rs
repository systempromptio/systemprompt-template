//! The Brain's words for its wired reads and governing actions, in Spanish.

use super::MoreWords;

#[expect(
    clippy::too_many_lines,
    reason = "one arm per key of the catalogue, read top to bottom"
)]
#[must_use]
pub(super) const fn text(key: MoreWords) -> &'static str {
    match key {
        MoreWords::ReadRefused => {
            "Tu cuenta no puede ver esta parte del Brain; un administrador decide quién la lee."
        },
        MoreWords::OverviewIntro => "Cuánto saben los agentes de tu equipo y si lo usan.",
        MoreWords::RecalledRecently => "Recordados, 30 días",
        MoreWords::Disputed => "En disputa",
        MoreWords::ColFacts => "Hechos vigentes",
        MoreWords::NeverRecalledTitle => "{{kind}}: nunca recordado",
        MoreWords::NeverRecalledWhy => {
            "Estos hechos están vigentes, pero ninguna sesión de agente ha recibido uno todavía. La recuperación puede estar reteniéndolos, o ninguna sesión pregunta por sus temas."
        },
        MoreWords::NeverRecalledNext => {
            "Abre sus hechos y lee Por qué se recuerda en uno de ellos."
        },
        MoreWords::OpenItsFacts => "Abrir sus hechos",
        MoreWords::InUse => "En uso",
        MoreWords::OverviewEmptyTitle => "Aún no se sabe nada",
        MoreWords::FactsIntro => "Busca un hecho, mira de dónde viene y actúa sobre él.",
        MoreWords::GraphIntro => {
            "Los temas de tus hechos y los vínculos que los hechos trazan entre ellos."
        },
        MoreWords::GraphEmptyTitle => "Aún no hay vínculos",
        MoreWords::GraphEmpty => {
            "Los vínculos vienen de hechos cuyos campos nombran otro tema, como una decisión que nombra a su cliente. Cuando existan esos hechos, aparecerán aquí."
        },
        MoreWords::SubjectsOne => "{{count}} tema",
        MoreWords::SubjectsOther => "{{count}} temas",
        MoreWords::LinksOne => "{{count}} vínculo",
        MoreWords::LinksOther => "{{count}} vínculos",
        MoreWords::GraphCount => "{{subjects}}, {{links}}",
        MoreWords::GraphCountCut => "{{subjects}}, {{links}}; se muestran los más conectados",
        MoreWords::Unsorted => "Sin tipo",
        MoreWords::GraphFind => "Buscar un tema",
        MoreWords::GraphFindHint => "Buscar un tema por nombre o tipo:id",
        MoreWords::Depth => "Hasta dónde mirar",
        MoreWords::DepthOne => "Vecinos",
        MoreWords::DepthTwo => "Dos pasos",
        MoreWords::Layout => "Disposición",
        MoreWords::Clustered => "Por tipo",
        MoreWords::Radial => "Radial",
        MoreWords::Fit => "Ajustar a la vista",
        MoreWords::GraphFilters => "Acotar el grafo",
        MoreWords::SubjectFacts => "Hechos sobre este tema",
        MoreWords::SubjectNone => "Ningún hecho visible para ti trata de este tema.",
        MoreWords::BackToGraph => "Volver al grafo",
        MoreWords::ActivityIntro => "Lo que el Brain dio a cada sesión de agente y lo que retuvo.",
        MoreWords::CorrectedWord => "El agente lo corrigió",
        MoreWords::CitedWord => "El agente lo citó",
        MoreWords::MoreRecalls => "Cargar recuperaciones anteriores",
        MoreWords::NothingHeld => "No se retuvo nada.",
        MoreWords::NothingGiven => "No se dio ningún hecho.",
        MoreWords::FactsHeld => "{{count}} hechos",
        MoreWords::Resolve => "Resolver",
        MoreWords::ResolveAsk => {
            "Decide esta disputa. Aceptarla retira el hecho. Desestimarla vuelve a confirmar el hecho cuando no queda otra disputa abierta sobre él."
        },
        MoreWords::ResolveNote => "Nota para el registro (opcional)",
        MoreWords::Uphold => "Aceptar: retirar el hecho",
        MoreWords::Dismiss => "Desestimar: el hecho se mantiene",
        MoreWords::Resolving => "Resolviendo…",
        MoreWords::Cancel => "Cancelar",
        MoreWords::ResolveRefused => "La disputa no se resolvió",
        MoreWords::DisputeSaid => "{{kind}}: {{reason}}",
        MoreWords::Replay => "Reproducir los últimos 30 días",
        MoreWords::ReplayTitle => "Lo que hicieron las reglas actuales en los últimos 30 días",
        MoreWords::ReplaySaid => {
            "Eventos releídos con las reglas actuales en los últimos 30 días: {{events}}. Crearían {{create}}, revisarían {{revise}} y disputarían {{dispute}} hechos; {{unchanged}} quedan igual. No se cambió nada."
        },
        MoreWords::ReplayFailed => "No se pudieron reproducir: {{skipped}}.",
        MoreWords::Close => "Cerrar",
        MoreWords::FieldOptional => "{{label}} (opcional)",
        MoreWords::HintDate => "Una fecha, como 2026-12-31",
        MoreWords::HintNumber => "Un número",
        MoreWords::HintEntity => "Otro sujeto al que este hecho enlaza, como tipo:id",
        MoreWords::HintChoice => "Uno de los valores que declara este tipo",
        MoreWords::Yes => "Sí",
        MoreWords::No => "No",
        MoreWords::FixedField => "{{label}} (identifica el hecho, no puede cambiar)",
        MoreWords::FormSubjectOf => "Sobre qué {{subject}} trata",
        MoreWords::FormPickKind => "Elige primero el tipo de hecho; sus campos aparecerán después.",
        MoreWords::EditFields => "Editar campos",
        MoreWords::SaveFields => "Guardar campos",
        MoreWords::Saving => "Guardando…",
        MoreWords::Erase => "Borrar",
        MoreWords::Erasing => "Borrando…",
        MoreWords::EraseAsk => {
            "¿Borrar este hecho para siempre? Se elimina y nunca podrá registrarse de nuevo. No se puede deshacer."
        },
        MoreWords::EraseYes => "Borrar para siempre",
        MoreWords::EditRefused => "Los campos no se guardaron",
        MoreWords::CmdMoreRecalls => "Brain: cargar recuperaciones anteriores",
        MoreWords::CmdTopic => "Brain: filtrar hechos por este tema",
        MoreWords::CmdGraphKind => "Grafo del Brain: mostrar solo este tipo",
        MoreWords::CmdGraphTopic => "Grafo del Brain: mostrar solo este tema",
        MoreWords::CmdDepthOne => "Grafo del Brain: solo vecinos",
        MoreWords::CmdDepthTwo => "Grafo del Brain: dos pasos",
        MoreWords::CmdClustered => "Grafo del Brain: ordenar por tipo",
        MoreWords::CmdRadial => "Grafo del Brain: disposición radial",
        MoreWords::CmdGraphFind => "Grafo del Brain: buscar un tema",
        MoreWords::CmdGraphFit => "Grafo del Brain: ajustar a la vista",
        MoreWords::CmdGraphPickClose => "Grafo del Brain: cerrar el selector",
        MoreWords::CmdCloseSubject => "Grafo del Brain: cerrar el tema",
        MoreWords::CmdAskResolve => "Brain: resolver esta disputa",
        MoreWords::CmdUphold => "Brain: aceptar la disputa y retirar el hecho",
        MoreWords::CmdDismiss => "Brain: desestimar la disputa, el hecho se mantiene",
        MoreWords::CmdCancelResolve => "Brain: dejar de resolver",
        MoreWords::CmdReplay => "Brain: reproducir los últimos 30 días con las reglas actuales",
        MoreWords::CmdCloseReplay => "Brain: cerrar la reproducción",
        MoreWords::CmdAskErase => "Brain: borrar este hecho",
        MoreWords::CmdErase => "Brain: borrar este hecho para siempre",
        MoreWords::CmdEditFields => "Brain: editar los campos de este hecho",
        MoreWords::CmdSaveFields => "Brain: guardar los campos",
        MoreWords::CmdCancelEdit => "Brain: dejar de editar campos",
        MoreWords::CmdFormFlag => "Brain: cambiar este campo del hecho nuevo",
        MoreWords::CmdEditFlag => "Brain: cambiar este campo del hecho",
        MoreWords::Today => "Hoy",
        MoreWords::Yesterday => "Ayer",
        MoreWords::AllStatuses => "Todos",
        MoreWords::FactsHeldOne => "{{count}} hecho",
        MoreWords::SessionLine => "Sesión {{session}}",
        MoreWords::OpenKindFacts => "Abrir los hechos de un tipo",
        MoreWords::KindRates => "Citado {{cited}}, corregido {{corrected}}",
        MoreWords::TabTaxonomy => "Taxonomía",
        MoreWords::CmdTabTaxonomy => "Brain: mostrar la taxonomía",
        MoreWords::TaxonomyIntro => {
            "Cómo se organiza el Brain: los tipos de hecho que guarda, los temas a los que pertenecen y cómo se enlazan los tipos."
        },
        MoreWords::TaxonomyKinds => "Tipos",
        MoreWords::ColWhat => "Qué guarda",
        MoreWords::NeverWord => "Nunca",
        MoreWords::TaxonomyTopics => "Temas",
        MoreWords::TopicsEmpty => "No hay temas declarados.",
        MoreWords::TaxonomyLinks => "Cómo se enlazan los tipos",
        MoreWords::LinksEmpty => "Aún ningún hecho enlaza un tipo con otro.",
        MoreWords::KindLink => "{{from}} → {{to}}",
        MoreWords::LinkVia => "Mediante {{field}}",
        MoreWords::TaxonomyGaps => {
            "Los sinónimos, los pesos de importancia y las audiencias de los temas aún no se muestran aquí."
        },
        MoreWords::KindPick => "Tipo",
        MoreWords::TopicPick => "Tema",
        MoreWords::AllKinds => "Todos los tipos",
        MoreWords::AllTopics => "Todos los temas",
        MoreWords::PickedKind => "Tipo: {{name}}",
        MoreWords::PickedTopic => "Tema: {{name}}",
        MoreWords::ActiveFilters => "Solo se muestra",
        MoreWords::Summary => "Resumen",
        MoreWords::SubjectWord => "Asunto",
        MoreWords::History => "Historial",
        MoreWords::EnteredBy => "Introducido por {{name}}",
        MoreWords::EnteredByTeam => "Introducido por un miembro del equipo",
        MoreWords::ByTeammate => "Un miembro del equipo",
        MoreWords::ByBrain => "El Brain",
        MoreWords::MoreActions => "Más acciones",
        MoreWords::FieldDays => "{{count}} días",
        MoreWords::GoneFact => {
            "Un hecho que ya se ha eliminado o que queda fuera de lo que puede leer"
        },
        MoreWords::GoneTitle => "Este hecho no está disponible",
        MoreWords::GoneCause => {
            "Puede que se haya borrado o sustituido, o que pertenezca a un proyecto o grupo que su cuenta no lee. Ser administrador no amplía lo que le muestra el Brain."
        },
        MoreWords::RecallGroupOne => "{{count}} recuperación en esta sesión",
        MoreWords::RecallGroupOther => "{{count}} recuperaciones en esta sesión",
        MoreWords::KindsByFacts => "Tipos por hechos vigentes",
        MoreWords::NeverRecalledHead => "Nunca recuperado",
    }
}
