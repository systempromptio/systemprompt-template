package io.systemprompt.mobile.feature.runs

/**
 * A reader of the JSON text an instance served, for display only: a served event's body becomes maps, lists,
 * strings, numbers, booleans and nulls, or null when the text is not JSON. Nothing read here is kept, compared or
 * acted on; it is only shown.
 */
internal object ServedJson {
    fun parse(text: String): Any? = runCatching { Reader(text).document() }.getOrNull()

    private class Reader(private val text: String) {
        private var at = 0

        fun document(): Any? {
            val value = value()
            space()
            require(at == text.length) { "trailing text" }
            return value
        }

        private fun value(): Any? {
            space()
            require(at < text.length) { "no value" }
            return when (text[at]) {
                '{' -> obj()
                '[' -> array()
                '"' -> string()
                else -> scalar()
            }
        }

        private fun obj(): Map<String, Any?> {
            val values = LinkedHashMap<String, Any?>()
            at += 1
            space()
            if (peek('}')) return values
            do {
                space()
                val key = string()
                space()
                expect(':')
                values[key] = value()
                space()
            } while (peek(','))
            expect('}')
            return values
        }

        private fun array(): List<Any?> {
            val values = mutableListOf<Any?>()
            at += 1
            space()
            if (peek(']')) return values
            do {
                values += value()
                space()
            } while (peek(','))
            expect(']')
            return values
        }

        private fun string(): String {
            expect('"')
            val out = StringBuilder()
            while (true) {
                require(at < text.length) { "unterminated string" }
                val c = text[at++]
                when (c) {
                    '"' -> return out.toString()
                    '\\' -> out.append(escape())
                    else -> out.append(c)
                }
            }
        }

        private fun escape(): Char {
            require(at < text.length) { "unterminated escape" }
            return when (val c = text[at++]) {
                'n' -> '\n'

                't' -> '\t'

                'r' -> '\r'

                'b' -> '\b'

                'f' -> '\u000C'

                'u' -> {
                    require(at + HEX_DIGITS <= text.length) { "short unicode escape" }
                    val code = text.substring(at, at + HEX_DIGITS).toInt(HEX)
                    at += HEX_DIGITS
                    code.toChar()
                }

                else -> c
            }
        }

        private fun scalar(): Any? {
            val start = at
            while (at < text.length && text[at] in SCALAR_CHARS) at += 1
            return when (val raw = text.substring(start, at)) {
                "true" -> true
                "false" -> false
                "null" -> null
                else -> raw.toLongOrNull() ?: raw.toDouble()
            }
        }

        private fun space() {
            while (at < text.length && text[at].isWhitespace()) at += 1
        }

        private fun peek(c: Char): Boolean = if (at < text.length && text[at] == c) {
            at += 1
            true
        } else {
            false
        }

        private fun expect(c: Char) {
            require(at < text.length && text[at] == c) { "expected $c" }
            at += 1
        }
    }

    private const val HEX = 16
    private const val HEX_DIGITS = 4
    private const val SCALAR_CHARS = "+-0123456789.eEtruefalsn"
}
