// The batch compile driver of the Kotlin lesson examples (ADR 034, "Kotlin").
//
// `lambdaria-content run-examples` writes this file into its work folder and
// runs it once per run with the source launcher:
//
//     java -cp <compiler jars> CompileDriver.java jobs.txt
//
// Starting a JVM and warming the compiler costs seconds, so instead of one
// `kotlinc` per example, this one JVM calls the compiler once per example.
// `jobs.txt` lists one job folder per line; each holds `args.txt`, the
// compiler's arguments one per line. For each job the driver writes the
// compiler's messages to `compile.err` and its exit code to `compile.exit`
// (0 compiled, 1 compile error, 3 the compiler itself failed), so every
// example's diagnostics stay apart.
//
// It prints nothing else and exits 0 once every job has run; any other exit
// means the driver itself failed.

import java.io.FileOutputStream;
import java.io.PrintStream;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.List;

import org.jetbrains.kotlin.cli.jvm.K2JVMCompiler;

public class CompileDriver {
    public static void main(String[] args) throws Exception {
        for (String line : Files.readAllLines(Path.of(args[0]), StandardCharsets.UTF_8)) {
            if (line.isBlank()) {
                continue;
            }
            Path job = Path.of(line);
            List<String> compilerArgs = Files.readAllLines(job.resolve("args.txt"), StandardCharsets.UTF_8);
            int code;
            try (PrintStream err = new PrintStream(
                    new FileOutputStream(job.resolve("compile.err").toFile()), true, StandardCharsets.UTF_8)) {
                try {
                    code = new K2JVMCompiler().exec(err, compilerArgs.toArray(new String[0])).getCode();
                } catch (Throwable failure) {
                    failure.printStackTrace(err);
                    code = 3;
                }
            }
            Files.writeString(job.resolve("compile.exit"), code + "\n", StandardCharsets.UTF_8);
        }
    }
}
