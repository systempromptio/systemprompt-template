package io.systemprompt.mobile.feature.api

/**
 * Every route of the app, by name, so a notification or a deep link can open a destination without knowing
 * which module draws it. A pattern is a path of literal segments and {name} arguments; the builders fill one in.
 * Both apps use the same route names (../../../shared/screens.yaml names the screens).
 */
object Routes {
    /** The intent extra that names the route to open, such as [approval] from an approval notification. */
    const val EXTRA_ROUTE = "io.systemprompt.mobile.extra.ROUTE"

    const val HOME = "home"
    const val DISABLED = "disabled/{feature}"

    const val CHAT = "chat"
    const val CHAT_AGENT = "chat/agent/{agent}"
    const val CHAT_CONVERSATION = "chat/conversation/{contextId}"
    const val CHAT_HISTORY = "chat/history"
    const val RUNS = "runs"
    const val RUN = "runs/run/{contextId}"
    const val RUNS_START = "runs/start"
    const val RUNS_SCHEDULES = "runs/schedules"
    const val APPROVALS = "approvals"
    const val APPROVAL = "approvals/request/{callId}"
    const val INBOX = "inbox"
    const val NOTIFICATION = "inbox/notification/{notificationId}"
    const val DOCUMENTS = "documents"
    const val DOCUMENT = "documents/document/{documentId}"
    const val PREFERENCES = "preferences"

    fun disabled(feature: String): String = fill(DISABLED, feature)

    fun agent(name: String): String = fill(CHAT_AGENT, name)

    /** A conversation the instance already holds, reopened by its context id (its stream resumes). */
    fun conversation(contextId: String): String = fill(CHAT_CONVERSATION, contextId)

    fun run(contextId: String): String = fill(RUN, contextId)

    fun approval(callId: String): String = fill(APPROVAL, callId)

    fun document(documentId: String): String = fill(DOCUMENT, documentId)

    /** One notification by its id (a push carries only that): the inbox resolves it to where it leads. */
    fun notification(notificationId: String): String = fill(NOTIFICATION, notificationId)

    /** The arguments of [route] when it is an instance of [pattern], else null. */
    fun match(pattern: String, route: String): RouteArguments? {
        val wanted = pattern.split('/')
        val given = route.split('/')
        val values = mutableMapOf<String, String>()
        val matches = wanted.size == given.size && wanted.zip(given).all { (part, value) ->
            val argument = part.startsWith('{') && part.endsWith('}')
            if (argument && value.isNotEmpty()) values[part.substring(1, part.length - 1)] = decode(value)
            if (argument) value.isNotEmpty() else part == value
        }
        return if (matches) RouteArguments(values) else null
    }

    private fun fill(pattern: String, value: String): String = pattern.substringBefore('{') + encode(value)

    // Why: an argument is one path segment; a slash or a percent sign in an id would split or garble it.
    private fun encode(value: String): String = value.replace("%", "%25").replace("/", "%2F")

    private fun decode(value: String): String = value.replace("%2F", "/").replace("%25", "%")
}

/** The {name} arguments a route carried. */
data class RouteArguments(val values: Map<String, String> = emptyMap()) {
    operator fun get(name: String): String? = values[name]
}
