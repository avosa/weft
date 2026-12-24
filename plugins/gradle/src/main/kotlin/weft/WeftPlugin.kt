package weft

import org.gradle.api.DefaultTask
import org.gradle.api.Plugin
import org.gradle.api.Project
import org.gradle.api.file.DirectoryProperty
import org.gradle.api.provider.Property
import org.gradle.api.tasks.Input
import org.gradle.api.tasks.InputFiles
import org.gradle.api.tasks.OutputDirectory
import org.gradle.api.tasks.PathSensitive
import org.gradle.api.tasks.PathSensitivity
import org.gradle.api.tasks.TaskAction
import org.gradle.process.ExecOperations
import java.io.File
import javax.inject.Inject

/** Where the project's weft.config is, and which binary to run. */
abstract class WeftExtension {
    /** The directory holding weft.config. Found by walking up when it is not set. */
    abstract val root: DirectoryProperty

    /** The binary to run. The WEFT variable, then the project-local toolchain, then PATH. */
    abstract val binary: Property<String>

    /** Where releases live, for a mirror. The published releases by default. */
    abstract val releaseBase: Property<String>

    /**
     * Where the generated Kotlin lands. Read from weft.config when it is not set.
     *
     * Gradle decides whether the task is up to date from this, so it has to be the directory Weft
     * actually writes, not a guess about where a project keeps its Kotlin.
     */
    abstract val output: DirectoryProperty
}

/**
 * Generates Compose before Kotlin compiles.
 *
 * The task is incremental on its inputs, so an unchanged component costs nothing, and the
 * generated directory is declared as an output so Gradle caches it like any other.
 */
abstract class WeftGenerate : DefaultTask() {
    @get:InputFiles
    @get:PathSensitive(PathSensitivity.RELATIVE)
    abstract val sources: org.gradle.api.file.ConfigurableFileCollection

    @get:OutputDirectory
    abstract val output: DirectoryProperty

    @get:Input
    abstract val root: Property<String>

    @get:Input
    abstract val binary: Property<String>

    @get:Inject
    abstract val exec: ExecOperations

    @TaskAction
    fun generate() {
        exec.exec {
            commandLine(binary.get(), "--root", root.get(), "build")
        }
    }
}

class WeftPlugin : Plugin<Project> {
    override fun apply(project: Project) {
        val extension = project.extensions.create("weft", WeftExtension::class.java)

        val root = extension.root.map { it.asFile }.orElse(project.provider { findRoot(project) })
        val binary = extension.binary.orElse(root.map { findBinary(it) })

        val task = project.tasks.register("weftGenerate", WeftGenerate::class.java) {
            group = "weft"
            description = "Generates Jetpack Compose from the shared Weft components."
            this.root.set(root.map { it.absolutePath })
            this.binary.set(binary)
            // Every Weft source, the tokens and the adapters: a change in any of them changes
            // what is generated.
            sources.from(
                // Exactly what Weft reads, in the directories weft.config names: a tree over the
                // whole root would track the generated output as an input of itself, and the task
                // would never be up to date.
                root.map { directory ->
                    project.files(
                        File(directory, "weft.config"),
                        *componentDirectories(directory)
                            .map { source ->
                                project.fileTree(source) {
                                    include("**/*.ui.vue", "**/*.ui.swift", "**/*.ui.kt")
                                }
                            }
                            .toTypedArray(),
                        project.fileTree(directory) {
                            include("tokens*.json", "adapters/*.toml")
                        },
                    )
                }
            )
            this.output.set(
                extension.output.orElse(
                    // Where the generated source lands is relative to the project weft.config
                    // belongs to, which is not always the module being built.
                    root.map { directory ->
                        project.layout.projectDirectory.dir(
                            File(directory, outputDirectory(directory)).absolutePath
                        )
                    }
                )
            )
        }

        project.tasks.register("weftInstall", WeftInstall::class.java) {
            group = "weft"
            description = "Downloads the Weft binary this project pins into .local/weft."
            this.root.set(root.map { it.absolutePath })
            this.releaseBase.set(extension.releaseBase.orElse(""))
        }

        // Before anything compiles Kotlin, whether that is the app or a test.
        project.tasks.matching { it.name.startsWith("compile") && it.name.contains("Kotlin") }
            .configureEach { dependsOn(task) }
    }

    /** The directory holding weft.config, searching the project and every parent. */
    private fun findRoot(project: Project): File {
        var directory: File? = project.projectDir
        while (directory != null) {
            if (File(directory, "weft.config").isFile) return directory
            directory = directory.parentFile
        }
        error(
            "Weft: no weft.config in ${project.projectDir} or any parent directory. " +
                "Run `weft init` at the root of your repository."
        )
    }

    /**
     * Where weft.config says this target's generated source goes.
     *
     * Weft's own fallback is `generated/<target>`, and this matches it, so a project that places
     * nothing still has one answer rather than two.
     */
    private fun outputDirectory(root: File): String {
        val config = File(root, "weft.config")
        if (!config.isFile) return "generated/android"
        var inOutput = false
        for (line in config.readLines()) {
            val trimmed = line.trim()
            if (trimmed.startsWith("[")) {
                inOutput = trimmed == "[output]"
                continue
            }
            if (!inOutput) continue
            val match = Regex("""^android\s*=\s*"([^"]+)"""").find(trimmed) ?: continue
            return match.groupValues[1]
        }
        return "generated/android"
    }

    /**
     * The directories weft.config says hold components, so a change to one re-runs the task and a
     * change to anything else does not. A project that names none keeps Weft's own default.
     */
    private fun componentDirectories(root: File): List<File> {
        val config = File(root, "weft.config")
        val fallback = listOf(File(root, "weft/components"))
        if (!config.isFile) return fallback
        for (line in config.readLines()) {
            val match = Regex("""^\s*components\s*=\s*\[(.*)]""").find(line) ?: continue
            val named = Regex(""""([^"]+)"""").findAll(match.groupValues[1])
                .map { File(root, it.groupValues[1]) }
                .toList()
            if (named.isNotEmpty()) return named
        }
        return fallback
    }

    /** The binary to run: the WEFT variable, the project-local toolchain, then PATH. */
    private fun findBinary(root: File): String {
        System.getenv("WEFT")?.let { return it }
        val local = File(root, ".local/weft/current/bin/weft")
        if (local.canExecute()) return local.absolutePath
        return "weft"
    }
}
