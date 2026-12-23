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
        val binary = extension.binary.orElse(project.provider { findBinary(project) })

        val task = project.tasks.register("weftGenerate", WeftGenerate::class.java) {
            group = "weft"
            description = "Generates Jetpack Compose from the shared Weft components."
            this.root.set(root.map { it.absolutePath })
            this.binary.set(binary)
            // Every Weft source, the tokens and the adapters: a change in any of them changes
            // what is generated.
            sources.from(
                project.fileTree(root) {
                    include("weft/**/*.ui.vue", "weft/**/*.ui.swift", "weft/**/*.ui.kt")
                    include("weft/**/*.json", "weft/**/*.toml", "weft.config")
                }
            )
            this.output.set(
                extension.output.orElse(
                    project.provider {
                        project.layout.projectDirectory.dir(
                            File(findRoot(project), outputDirectory(findRoot(project))).path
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

    /** The binary to run: the WEFT variable, the project-local toolchain, then PATH. */
    private fun findBinary(project: Project): String {
        System.getenv("WEFT")?.let { return it }
        val local = File(findRoot(project), ".local/weft/current/bin/weft")
        if (local.canExecute()) return local.absolutePath
        return "weft"
    }
}
