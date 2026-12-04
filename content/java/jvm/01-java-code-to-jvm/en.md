+++
title = "From code to the JVM"
npc = "Mr. Torquato Fornalha"
hello = [
  "Good morning! That factory back there is the JVM, and I tend its furnace.",
  "It doesn't understand your .java. It understands bytecode, one order at a time.",
]
after = "A cold furnace is slow. Heat it up before you open the gate."

[techniques.aligned-release]
name = "Bytecode at the image's version"
desc = "Align the compiler release with the image's JVM: a Java 21 .class (65) does not run on Java 17."

[techniques.warm-up-before-ready]
name = "Warm up before traffic"
desc = "Synthetic traffic on the hot endpoints before readiness, and traffic let in gradually, so the JIT compiles before the customer arrives."

[techniques.floor-mod]
name = "Math.floorMod for the index"
desc = "% keeps the sign of the dividend; to pick a partition by hash, use Math.floorMod."
+++

# From .java to .class

- javac produces bytecode, orders for the JVM. The same .class runs on any system with a JVM, but not on an older version.
- The .class carries its version (65 is Java 21, 61 is Java 17). I align the build's release with the runtime image.
- The JVM is a stack machine: an instruction pops operands off the top and pushes the result, and only istore writes to the variable.

## ideia.md

```md
# From .java to .class
- **javac** produces **bytecode**: orders for the JVM (Java Virtual Machine), not for the processor.
- The same `.class` runs on any system with a JVM. On an older JVM, it doesn't.
- The `.class` carries its own version: 65 is Java 21, 61 is Java 17.
- The JVM is a **stack machine**: each call gets a frame, with local variables and an operand stack.
```

```notes
2 = "The JDK (Java Development Kit) ships javac. Just running needs the JRE (Java Runtime Environment). In the container, only the runtime."
4 = "It's bytes 5 to 8 of the `.class`: 0x41 = 65. Check with `javap -v`."
5 = "The stack doesn't tie bytecode to any CPU's registers and keeps instructions short. When compiling, the JIT maps it to the real registers."
```

```panel
kind = "flow"
title = "The road to the CPU"
caption = "The class loader, the interpreter and the JIT come in chapter 3."
steps = [
  ".java",
  "javac",
  ".class",
  "class loader",
  "interpreter",
  "JIT",
  "machine code",
]
```

## OperandStack.java

```java
import java.util.ArrayDeque;
import java.util.Deque;

public class OperandStack {
    public static void main(String[] args) {
        // frame locals: 0 = limit, 1 = sum, 2 = i
        int[] local = {4, 2, 4};
        Deque<Integer> stack = new ArrayDeque<>();
        // sum += i, as javac generates it
        String[] code =
            {"iload_1", "iload_2", "iadd", "istore_1"};
        for (String op : code) {
            switch (op) {
                case "iload_1" -> stack.push(local[1]);
                case "iload_2" -> stack.push(local[2]);
                case "iadd" ->
                    stack.push(stack.pop() + stack.pop());
                case "istore_1" -> local[1] = stack.pop();
            }
            System.out.printf("%-8s stack=%-6s sum=%d%n",
                op, stack, local[1]);
        }
    }
}
```

```output
iload_1  stack=[2]    sum=2
iload_2  stack=[4, 2] sum=2
iadd     stack=[6]    sum=2
istore_1 stack=[]     sum=6
```

```notes
7 = "Local variables are numbered from 0, parameters first."
17 = "iadd only touches the stack: the sum stays 2 until istore_1."
```

```panel
kind = "table"
title = "javap -c of sum += i"
caption = "The simulator does exactly what javac generated."
header = ["Position", "Instruction"]
rows = [
  ["15", "`iload_1`"],
  ["16", "`iload_2`"],
  ["17", "`iadd`"],
  ["18", "`istore_1`"],
]
```

## incidente-versao.log

{{quiz:c1-incident-1}}

# Arithmetic that bites in production

- Integer division truncates toward zero and % keeps the sign of the dividend. A hash index calls for Math.floorMod.
- += hides a cast: byte 120 += 10 gives -126, and b = b + 10 doesn't even compile.
- Math.abs(Integer.MIN_VALUE) is still negative, so abs doesn't protect the index.
- && and || stop early. & and | evaluate both sides and throw an NPE in the null check.

## Arithmetic.java

```java
public class Arithmetic {
    public static void main(String[] a) {
        System.out.println("-7 / 2 = " + (-7 / 2));
        System.out.println("-7 % 3 = " + (-7 % 3));
        System.out.println("floorMod = "
            + Math.floorMod(-7, 3));
        byte b = 120;
        b += 10;
        System.out.println("byte = " + b);
        String coupon = null;
        System.out.println("coupon: " + (coupon != null
            && coupon.startsWith("PIX")));
    }
}
```

```output
-7 / 2 = -3
-7 % 3 = -1
floorMod = 2
byte = -126
coupon: false
```

```notes
3 = "Integer division truncates toward zero, not down."
4 = "The remainder keeps the sign of the dividend: -1, not 2."
6 = "floorMod always gives 0 to 2: it works for a hash index."
8 = "+= becomes i2b in the bytecode: it truncates to 8 bits without warning."
12 = "&& doesn't even look at the right side: no NPE (NullPointerException)."
```

```panel
kind = "list"
title = "Two more that bite"
items = [
  "`&` and `|` on boolean always evaluate both sides. Only `&&` and `||` stop once they know the answer.",
  "int goes from -2147483648 to 2147483647: the smallest has no positive. `Math.abs(Integer.MIN_VALUE)` returns the same value, negative.",
]
```

## armadilha.java

{{quiz:c2-trap-1}}

# The JIT heats the furnace

- A class loads the 1st time it is used. The interpreter counts calls, C1 compiles fast and C2 optimizes with the profile.
- javac barely optimizes. The JIT does, with real traffic: that's why the service starts slow and speeds up.
- TieredStopAtLevel=1 is for tests and command-line tools, not for a long-lived service.
- A loop with nanoTime is not a benchmark: the JIT may eliminate the work. I use JMH.

## ideia.md

```md
# The JIT heats the furnace
- A class only loads when someone uses it: the class loader reads it, the JVM verifies it and runs the `static`.
- The interpreter runs the bytecode and counts calls and loop iterations.
- A hot method goes to **C1**: it compiles fast and keeps counting. If it stays hot, **C2** recompiles it with the profile.
- Compilation runs on separate threads: the code keeps the old version until the new one is ready.
- `javac` barely optimizes. The JIT is what optimizes.
```

```notes
3 = "OSR (On-Stack Replacement) compiles the loop that is already running."
4 = "C2 does inlining and escape analysis: an `Item` that never leaves the method doesn't even go to the heap."
6 = "C2 also deletes math whose result nobody reads (dead code elimination). That's why timing a loop with nanoTime misleads."
```

```panel
kind = "bars"
title = "Measured on the page (Apple M4 Pro, JDK 21)"
caption = "Same code, 3 phases. On your machine the numbers change, not the shape."
unit = "µs per batch of 20 calls"
items = [
  { label = "interpreter", value = 560.0, color = "erro", text = "~560" },
  { label = "C1", value = 55.0, color = "num", text = "~55" },
  { label = "C2", value = 3.0, color = "ok", text = "~3" },
]
```

## WarmUp.java

```java
public class WarmUp {
    // batch cost in µs: medians from the page
    static int cost(String mode, int batch) {
        return switch (mode) {
            case "default" -> batch <= 6 ? 260
                : batch <= 53 ? 55 : 3;
            case "C1 only" -> batch <= 6 ? 255 : 30;
            case "C2 only" -> batch <= 12 ? 255 : 3;
            default -> 560;
        };
    }

    public static void main(String[] a) {
        String[] modes =
            {"default", "C1 only", "C2 only", "-Xint"};
        for (String m : modes) {
            int total = 0;
            for (int b = 1; b <= 100; b++)
                total += cost(m, b);
            System.out.printf("%-7s %5d us, end %3d%n",
                m, total, cost(m, 100));
        }
    }
}
```

```output
default  4286 us, end   3
C1 only  4350 us, end  30
C2 only  3324 us, end   3
-Xint   56000 us, end 560
```

```notes
5 = "Default: interpreter, C1 at batch 6 and C2 at batch 53."
7 = "`-XX:TieredStopAtLevel=1`: stops at C1. Reaches ~30 at batch 7, before the default, but never goes below it."
8 = "`-XX:-TieredCompilation`: skips C1 and jumps straight to C2."
9 = "`-Xint`: interpreter only, the line never comes down."
```

```panel
kind = "list"
title = "Run it for real"
items = [
  "`javac WarmUpJit.java` and then `java WarmUpJit`, with `-XX:TieredStopAtLevel=1`, `-XX:-TieredCompilation` or `-Xint`.",
  "`java -Xlog:jit+compilation=debug WarmUpJit | grep orderTotal` shows when each compilation starts.",
]
```

## armadilha.java

{{quiz:c3-trap-1}}

# Warm-up in production

- Readiness passes when the context is up, but the code is still in the interpreter and C1. That's why p99 stays high in the first minutes of the deploy.
- I send synthetic traffic before ready, let traffic in gradually and don't throttle the CPU during startup.
- I separate startup (until ready) from warm-up (until peak) before choosing a tool.

## incidente-deploy.log

{{quiz:c4-incident-1}}

## ideia.md

```md
# Startup × warm-up
- **Startup**: loading classes and building the Spring context, until the pod is ready.
- **Warm-up**: the JIT reaching peak, after readiness.
- I measure which of the two weighs more, and only then choose the tool.
```

```notes
3 = "Why Java and not Go? Go compiles ahead and doesn't warm up, but it doesn't optimize with real traffic either."
```

```panel
kind = "table"
title = "Which tool helps with what"
caption = "CDS (Class Data Sharing). AOT (Ahead-Of-Time). CRaC (Coordinated Restore at Checkpoint)."
header = ["Option", "Stores", "Helps with"]
rows = [
  ["AppCDS", "already processed classes", "startup"],
  ["AOT cache (JDK 24+)", "loaded and linked classes; in 25, profiles", "startup and, in 25, warm-up"],
  ["CRaC", "snapshot of the warmed-up JVM", "both"],
  ["Native Image", "native executable", "startup, with a lower peak"],
]
```

# Going deeper: what the interviewer digs into

- A class is its name plus the loader that defined it. Each loader asks its parent before searching.
- NoClassDefFoundError "Could not initialize class" is a static that already blew up, not a missing jar.
- C2 speculates and backs off with an uncommon trap. A megamorphic call loses inlining.
- A full code cache turns off the JIT with no exception, and the AOT cache only works with the same JDK and classpath.

## incidente-init.log

{{quiz:c5-incident-1}}

## jit-volta-atras.md

```md
# The JIT speculates and backs off
- C2 speculates with the profile: only saw one type at that call? It inlines it.
- Each assumption gets a guard. If it fails, it fires an **uncommon trap**.
- The frame goes back to the interpreter, the code is **made not entrant** and the method is recompiled.
- 1 or 2 types at the call: inlining. 3 or more: **megamorphic**, no inlining and no escape analysis.
- Confirm with JMH or a profiler. Don't make it a design rule.
- Compiled code lives in the **code cache**: off the heap, with a maximum size (240 MB by default).
```

```panel
kind = "list"
title = "How to see it"
items = [
  "`-XX:+PrintCompilation` marks `made not entrant`.",
  "JFR (Java Flight Recorder): event `jdk.Deoptimization`, on in the default profile.",
]
```

```panel
kind = "list"
title = "AOT (Ahead-Of-Time) cache"
items = [
  "Only works with the same JDK version, the same OS and architecture, and the training classpath.",
  "When it doesn't match, the default is to warn and go on without it. `-XX:AOTMode=on` makes startup fail.",
]
```

## incidente-codecache.log

{{quiz:c5-incident-2}}
