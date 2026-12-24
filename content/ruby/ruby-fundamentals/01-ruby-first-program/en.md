+++
title = "From `ruby hello.rb` to a running script"
npc = "Master Ione Farol"
hello = [
  "Come closer. In Ruby, a text file and the `ruby` command are enough.",
  "We will print, read an error to the end, and speak up properly when something goes wrong.",
]
after = "Well done. Read the top of an error, talk to people with `puts`, investigate with `p` and, when you fail, tell the shell."

[techniques.read-ruby-backtrace-from-top]
name = "Read an error from the top"
desc = "The first line gives the file, line, message and error class. The `from` lines below it show who called down to there."

[techniques.p-to-debug-puts-to-report]
name = "`p` to investigate, `puts` to report"
desc = "`puts` writes text for a person. `p` shows the value as it is: quotes, `\\n`, `nil` and brackets appear, and it returns that same value."

[techniques.warn-and-exit-nonzero]
name = "Fail on stderr, with a non-zero code"
desc = "Write the problem with `warn` and end with `exit 1`, or do both with `abort`. Then `>` carries only the data and whoever called the script sees the failure."
+++

# A first script

- A Ruby script is a text file ending in `.rb`.
- `ruby hello.rb` runs it from top to bottom.
- `#{...}` puts a value inside a string.

## ideia.md

```md
# A first script
- There is no class and no main function: Ruby runs the file line by line. These lessons use Ruby 4.0.
- `puts` writes a value to the terminal and ends the line.
- `guest = "Ada"` gives a value a name; you do not declare a type.
- Inside double quotes, `#{...}` is replaced by the result of the code within. This is called interpolation.
- Inside single quotes, the text comes out as written.
- `irb` opens an interactive terminal: type `4 * 6`, press Enter and see `=> 24`. Good for trying things.
- See the Ruby docs, "Kernel".
- In Lambdaria, the server has the same kind of starting point in `crates/server/src/main.rs`, in Rust.
```

```notes
2 = "No ceremony: the first line of the file is already a statement."
```

## hello.rb

```ruby
guest = "Ada"
puts "harbor open"
puts "welcome, #{guest}"
puts "seats: #{4 * 6}"
puts 'seats: #{4 * 6}'
```

```output
harbor open
welcome, Ada
seats: 24
seats: #{4 * 6}
```

```notes
3 = "The variable goes into the text."
4 = "The sum is worked out before it goes in."
5 = "Single quotes: nothing is replaced."
```

## crates.rb

```ruby
crates = 3
weight = 12
puts "total: #{crates * weight} kg"
crates = 5
puts "total: #{crates * weight} kg"
```

```output
total: 36 kg
total: 60 kg
```

```notes
4 = "The name stands for 5 from here on."
5 = "What was already printed does not change."
```

# `puts`, `p` and `pp`

- `puts` writes for whoever uses the program.
- `p` shows the value the way Ruby sees it.
- `pp` lays big values out over several lines.

## ideia.md

```md
# puts, p and pp
- `puts` writes the text of the value. For `nil` (no value), it writes an empty line.
- With a list such as `["rope", "sail"]` (an array), `puts` writes one item per line.
- `p` writes the inspected form: quotes around text, `nil`, brackets and escapes such as `\n` (line break) and `\t` (tab).
- That makes `p` the debugging tool: hidden spaces and line breaks show up.
- `p` also returns the value, so you can put it in the middle of an expression.
- `pp` (pretty print) does what `p` does and breaks long structures over several lines.
- See the Ruby docs, "Kernel".
```

## show.rb

```ruby
name = "Ada"
puts name
p name
puts nil
p nil
puts ["rope", "sail"]
p ["rope", "sail"]
```

```output
Ada
"Ada"

nil
rope
sail
["rope", "sail"]
```

```notes
3 = "The quotes say: this is a string."
4 = "Just an empty line."
6 = "One item per line."
7 = "The whole list, on one line."
```

## inspect.rb

```ruby
code = p "A7"
puts "letters: #{code.length}"
cargo = { boat: "Seagull", crates: [120, 340, 560, 780, 910], note: "stacked by the north door, under the blue tarp" }
pp cargo
```

```output
"A7"
letters: 2
{boat: "Seagull",
 crates: [120, 340, 560, 780, 910],
 note: "stacked by the north door, under the blue tarp"}
```

```notes
1 = "`p` prints and hands the string back to `code`."
3 = "A hash: pairs of key and value."
4 = "Too long for one line: `pp` breaks it."
```

## incidente-cupom.log

{{quiz:c2-incident-1}}

# Reading an error

- An uncaught exception stops the program.
- The first line says where and what failed.
- The `from` lines show the way there.

## ideia.md

```md
# Reading an error
- An exception is an error that interrupts what was going on. Uncaught, the script ends there.
- The shape is `file:line:in 'method': message (Class)`.
- Below it, Ruby usually shows the line of code and underlines the exact spot with `^` (the `error_highlight` feature).
- The `from` lines are the backtrace: each one is who called the one before. The first line of the report is the deepest place.
- `def name(value)` ... `end` defines a method, a named piece of code.
- `NoMethodError` shows up when a value does not have the method you asked for.
- See the Ruby docs, "Exceptions".
```

## dock.rb

```ruby
def dock(berth)
  berth.upcase
end

puts "checking berths"
puts dock("north")
puts dock(7)
```

```output
checking berths
NORTH
dock.rb:2:in 'Object#dock': undefined method 'upcase' for an instance of Integer (NoMethodError)

  berth.upcase
       ^^^^^^^
	from dock.rb:7:in '<main>'
```

```notes
2 = "It fails here: a number has no `upcase`."
7 = "The failing call came from here."
```

## divide.rb

```ruby
def share(fish, crew)
  fish / crew
end

puts share(12, 4)
puts share(12, 0)
```

```output
3
divide.rb:2:in 'Integer#/': divided by 0 (ZeroDivisionError)
	from divide.rb:2:in 'Object#share'
	from divide.rb:6:in '<main>'
```

```notes
2 = "Dividing an integer by zero raises `ZeroDivisionError`."
```

## incidente-relatorio.log

{{quiz:c3-incident-1}}

# Failing properly

- Errors go to stderr, data to stdout.
- The exit code says whether it worked.
- `abort` warns and exits with code 1.

## ideia.md

```md
# Failing properly
- A program has two outputs: standard output (stdout) for data and standard error (stderr) for warnings.
- `warn "..."` and `$stderr.puts "..."` write to stderr. With `>`, the shell redirects only stdout.
- Reaching the end, a script exits with code 0: success. `exit 1` leaves at once with code 1: failure.
- `abort "..."` writes the message to stderr and exits with code 1.
- `if condition` ... `end` runs the middle only when the condition is true.
- In the shell, `echo $?` shows the last command's code. Cron and CI decide by it, not by the text.
```

## check_files.rb

```ruby
found = 2
expected = 3
if found < expected
  warn "error: missing files: #{expected - found}"
  exit 1
end
puts "all files present"
```

```output
error: missing files: 1
exit status 1
```

```notes
4 = "The message goes to stderr."
5 = "Nothing after this runs."
```

## stop.rb

```ruby
puts "reading the cargo list"
abort "error: the cargo list is empty"
puts "done"
```

```output
reading the cargo list
error: the cargo list is empty
exit status 1
```

```notes
2 = "Warns on stderr and exits with code 1."
```

## commands.sh

```bash
ruby check_files.rb > report.txt
echo $?
```

```notes
1 = "Only stdout goes into the file; the warning stays on the terminal."
2 = "Shows the exit code: here, 1."
```

## armadilha-envio.rb

{{quiz:c4-trap-1}}

## incidente-cron.log

{{quiz:c4-incident-1}}

## incidente-deploy.log

{{quiz:c4-incident-2}}

# Extra: frozen strings and warnings

- A magic comment freezes string literals.
- `ruby -w` turns on the interpreter's warnings.

## ideia.md

```md
# Frozen strings and warnings
- `# frozen_string_literal: true` is a magic comment: on the first line, it freezes the fixed strings written in quotes in the file. One with `#{...}` is built while the program runs and is not frozen.
- A frozen string cannot be changed. Trying raises `FrozenError`.
- `<<` appends to the string itself: that is a change. `+`, instead, makes a new string and leaves the original as it is.
- `frozen?` asks whether a value is frozen.
- `ruby -w file.rb` turns warnings on: suspicious things that do not stop the program, such as a variable never used.
- Warnings go to stderr and the exit code stays 0.
- The second island comes back to references and freezing.
```

## greeting.rb

```ruby
# frozen_string_literal: true

greeting = "ahoy"
puts greeting.frozen?
greeting << " captain"
```

```output
true
greeting.rb:5:in '<main>': can't modify frozen String: "ahoy" (FrozenError)
```

```notes
1 = "It must come before the code."
5 = "Changing a frozen string fails."
```

## warning.rb

```ruby
def total
  leftover = 10
  42
end

puts total
```

```output
42
warning.rb:2: warning: assigned but unused variable - leftover
```

```notes
2 = "Assigned and never read: `-w` warns."
6 = "The program still runs to the end."
```
