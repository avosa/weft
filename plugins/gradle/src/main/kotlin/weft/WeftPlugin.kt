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

        // One question to the compiler, answered once at configuration time: what this project
        // reads, and where this target writes. Nothing below works either out for itself.
        val described = project.provider { Description.read(binary.get(), root.get()) }

        val task = project.tasks.register("weftGenerate", WeftGenerate::class.java) {
            group = "weft"
            description = "Generates Jetpack Compose from the shared Weft components."
            this.root.set(root.map { it.absolutePath })
            this.binary.set(binary)
            // Exactly what Weft reads, named by the compiler. A tree over the whole root would
            // track the generated output as an input of itself, and the task would never be up to
            // date; a guess at the extensions would miss a language the compiler learns next.
            sources.from(
                project.provider {
                    val facts = described.orNull
                    if (facts == null) {
                        // No Weft to ask yet. `weftInstall` fixes that; until it runs, the task
                        // watches what Weft has always placed by default.
                        project.files(
                            File(root.get(), "weft.config"),
                            project.fileTree(root.get()) {
                                include("weft/components/**", "tokens*.json", "adapters/*.toml")
                            },
                        )
                    } else {
                        project.files(
                            *facts.watched.filter { it.isFile }.toTypedArray(),
                            *facts.componentDirectories
                                .map { project.fileTree(it) }
                                .toTypedArray(),
                        )
                    }
                }
            )
            this.output.set(
                extension.output.orElse(
                    // Where the generated source lands is relative to the project weft.config
                    // belongs to, which is not always the module being built.
                    project.provider {
                        val facts = described.orNull
                        val directory = facts?.root ?: root.get()
                        val out = facts?.output ?: "generated/android"
                        project.layout.projectDirectory.dir(File(directory, out).absolutePath)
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

    /** The binary to run: the WEFT variable, the project-local toolchain, then PATH. */
    private fun findBinary(root: File): String {
        System.getenv("WEFT")?.let { return it }
        val local = File(root, ".local/weft/current/bin/weft")
        if (local.canExecute()) return local.absolutePath
        return "weft"
    }
}
