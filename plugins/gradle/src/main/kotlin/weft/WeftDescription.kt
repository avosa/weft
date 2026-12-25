package weft

import groovy.json.JsonSlurper
import java.io.File

/**
 * The one build description, as the compiler writes it.
 *
 * Everything this plugin needs to know about a project comes from `weft project describe --json`.
 * It used to read weft.config with two regular expressions of its own and carry a list of the
 * extensions Weft reads; both were copies of the compiler's knowledge, and both went stale the
 * moment the compiler learned a new language or a new place to write.
 */
data class Description(
    /** The project root, absolute. Every path below is relative to it. */
    val root: File,
    /** Every file a change is a reason to compile again. */
    val watched: List<File>,
    /** The directories components are read from, so a file new since this description counts. */
    val componentDirectories: List<File>,
    /** Where this target writes, relative to the root. */
    val output: String,
) {
    companion object {
        /** The target this plugin generates for. */
        const val TARGET: String = "android"

        /** Where Weft writes when a project places nothing, which this matches rather than guesses. */
        private const val FALLBACK_OUTPUT: String = "generated/android"

        /**
         * Ask the compiler. Returns null where it could not be run at all — a machine with no Weft
         * yet, which `weftInstall` is there to fix — so the caller can fall back rather than fail
         * at configuration time.
         */
        @Suppress("UNCHECKED_CAST")
        fun read(binary: String, root: File): Description? {
            val said = run(binary, root) ?: return null
            val parsed = runCatching { JsonSlurper().parseText(said) as Map<String, Any?> }
                .getOrNull() ?: return null
            val described = File(parsed["root"] as? String ?: root.absolutePath)
            val inputs = parsed["inputs"] as? Map<String, Any?> ?: return null

            val components = (inputs["components"] as? List<String> ?: emptyList())
                .map { File(described, it) }
            val paths = buildList {
                (inputs["config"] as? String)?.let { add(File(described, it)) }
                (inputs["lock"] as? String)?.let { add(File(described, it)) }
                (inputs["adapters"] as? String)?.let { add(File(described, it)) }
                for (layer in inputs["tokens"] as? List<Map<String, Any?>> ?: emptyList()) {
                    (layer["path"] as? String)?.let { add(File(described, it)) }
                }
                for (source in inputs["sources"] as? List<Map<String, Any?>> ?: emptyList()) {
                    (source["path"] as? String)?.let { add(File(described, it)) }
                }
            }

            val targets = parsed["targets"] as? List<Map<String, Any?>> ?: emptyList()
            val mine = targets.firstOrNull { it["id"] == TARGET }
            return Description(
                root = described,
                watched = paths.distinct(),
                componentDirectories = components,
                output = mine?.get("out") as? String ?: FALLBACK_OUTPUT,
            )
        }

        private fun run(binary: String, root: File): String? {
            val command = listOf(binary, "--root", root.absolutePath, "project", "describe", "--json")
            return runCatching {
                val process = ProcessBuilder(command).redirectErrorStream(false).start()
                val said = process.inputStream.bufferedReader().readText()
                if (process.waitFor() == 0 && said.isNotBlank()) said else null
            }.getOrNull()
        }
    }
}
