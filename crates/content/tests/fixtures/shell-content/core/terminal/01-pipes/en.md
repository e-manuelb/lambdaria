+++
title = "Pipes"
npc = "Operator Lia"
hello = ["Let's connect commands."]
after = "Now the commands talk."
+++

# Connecting commands

- A pipe connects one command's output to the next one's input.

## contagem.sh

```bash
printf 'b\na\nb\n' | sort | uniq -c
```

```output
      1 a
      2 b
```

## saida.sh

```bash
false
echo "status: $?"
ls /missing 2>/dev/null
echo "status: $?"
```

```output
status: 1
status: 2
```

## erros.sh

```bash
ls /missing > all.txt 2>&1
echo "file: $(cat all.txt)"
ls /missing 2>&1 > only-out.txt
echo "file: $(wc -c < only-out.txt) bytes"
```

```output
file: ls: cannot access '/missing': No such file or directory
ls: cannot access '/missing': No such file or directory
file: 0 bytes
```

## Total.java

```java
public class Total {
    public static void main(String[] args) {
        System.out.println(150 + 275);
    }
}
```

```output
425
```

```rust name=total.rs
fn main() {
    println!("{}", 150 + 275);
}
```

```output
425
```

## servico.sh

```bash
# Transcript: needs systemd
systemctl is-active ssh
```

```output
active
```
