+++
title = "Strings, bytes and runes"
npc = "Master Rune Vidal"
hello = [
  "Ah, a traveller with words. Careful: what looks like one letter on the page may be two bytes in memory.",
  "Learn what a string really holds, and you will stop cutting names in half.",
]
after = "Well done. Count runes when you mean characters, cut only on rune boundaries, and build long strings with a Builder."

[techniques.count-runes-not-bytes]
name = "Count runes, not bytes"
desc = "`len` counts bytes. When you mean characters, count runes with `utf8.RuneCountInString` or loop with `range`, and let a limit on characters be a limit on runes."

[techniques.cut-on-rune-boundaries]
name = "Cut on rune boundaries"
desc = "Slicing a string by byte index can split a multi-byte character in two. Convert to runes, or use a helper that respects boundaries, before you cut text a user will read."

[techniques.build-with-strings-builder]
name = "Build with strings.Builder"
desc = "Using `+=` in a loop copies the whole string each time. Collect the pieces in a `strings.Builder` and call `String` once at the end."
+++

# A string is bytes

- A string is a read-only sequence of bytes.
- `len` counts those bytes, and indexing gives one byte.
- You cannot change a byte inside a string.

## ideia.md

```md
# A string is bytes
- A Go string is an immutable sequence of bytes. It usually holds UTF-8 text, but the language does not insist.
- `len(s)` is the number of bytes, and `s[i]` is the byte at position `i`, a number from 0 to 255.
- The text `café` has four characters, but `é` takes two bytes in UTF-8, so `len` says 5.
- `%x` prints the bytes of a string in hexadecimal, which shows what is really stored.
- Assigning to `s[i]` is a compile error: a string cannot be changed in place. Functions like `strings.ToUpper` return a new string, so use the result.
- See the Go blog post on strings, and the spec sections "String types" and "Conversions".
```

```notes
4 = "Four characters, five bytes."
5 = "A way to look at the real bytes."
6 = "A discarded result changes nothing."
```

## bytes_len.go

```go
package main

import "fmt"

func main() {
	s := "café"
	fmt.Println(len(s), s[0], s[3])
	fmt.Printf("%x\n", s)
}
```

```output
5 99 195
636166c3a9
```

```notes
6 = "A string with one two-byte character."
7 = "`len` counts bytes, and `s[3]` is the first byte of the é."
8 = "The hexadecimal view of the five bytes."
```

## immutable.go

```go
package main

import "fmt"

func main() {
	s := "go"
	s[0] = 'G'
	fmt.Println(s)
}
```

```output
# command-line-arguments
./immutable.go:7:2: cannot assign to s[0] (neither addressable nor a map index expression)
```

```notes
7 = "You cannot assign to a byte of a string."
```

# Runes and UTF-8

- A rune is a Unicode code point, held in an int32.
- `range` over a string walks runes, not bytes.
- Slicing by byte index can cut a character in half.

## ideia.md

```md
# Runes and UTF-8
- A `rune` is a Unicode code point, an alias of `int32`. `'é'` is a rune, and `"é"` is a string.
- `for i, r := range s` walks the runes of `s`. `i` is the byte position where the rune starts, so it jumps by more than one for wide characters.
- `utf8.RuneCountInString(s)` counts characters, and so does `len([]rune(s))`, which also builds a slice.
- `s[a:b]` slices by byte position. If `a` or `b` falls in the middle of a character, the piece is not valid text.
- To cut by characters, convert to `[]rune`, cut, and convert back.
- See the docs of `unicode/utf8` and the Go blog post on strings.
```

```notes
3 = "The index is the start of each rune in bytes."
4 = "The package function avoids building a slice."
5 = "Slicing counts bytes, not characters."
```

## runes.go

```go
package main

import (
	"fmt"
	"unicode/utf8"
)

func main() {
	s := "café"
	fmt.Println(len(s), utf8.RuneCountInString(s), len([]rune(s)))
	for i, r := range s {
		fmt.Println(i, string(r), r)
	}
}
```

```output
5 4 4
0 c 99
1 a 97
2 f 102
3 é 233
```

```notes
10 = "Bytes, then runes counted two ways."
11 = "`i` is the byte index and `r` is the rune."
```

## cut_text.go

```go
package main

import "fmt"

func firstN(s string, n int) string {
	r := []rune(s)
	if len(r) <= n {
		return s
	}
	return string(r[:n])
}

func main() {
	s := "São Paulo"
	fmt.Printf("%q\n", s[:2])
	fmt.Println(firstN(s, 3))
}
```

```output
"S\xc3"
São
```

```notes
6 = "Converts to runes so the cut counts characters."
15 = "Two bytes land in the middle of the ã."
16 = "Three characters, whole."
```

## trap_initial.go

{{quiz:c2-trap-1}}

## incident_truncated_name.log

{{quiz:c2-incident-1}}

# Building strings

- `[]byte(s)` and `string(b)` copy the data.
- `strings.Builder` appends without copying the whole text each time.
- `bytes.Buffer` does the same for bytes, and also reads.

## ideia.md

```md
# Building strings
- `[]byte(s)` makes a new slice with a copy of the bytes, and `string(b)` makes a new string from a slice. Changing `b` later does not change the string.
- `s += x` builds a new string with every byte of both parts. Inside a loop, the copying adds up to the square of the size.
- A `strings.Builder` keeps a growing buffer. `WriteString`, `WriteByte` and `WriteRune` append, and `String()` returns the result without a final copy.
- `fmt.Fprintf(&sb, ...)` writes into a Builder, since a pointer to it is an `io.Writer`.
- A `bytes.Buffer` is the same idea for bytes, and it can be read back too.
- A Builder must not be copied after first use. Keep it as a local variable or behind a pointer.
- See the docs of `strings.Builder` and `bytes.Buffer`.
```

```notes
2 = "Each conversion allocates a copy."
3 = "The cost of `+=` grows with every round."
4 = "One growing buffer, one final string."
7 = "Copying a used Builder panics."
```

## builder.go

```go
package main

import (
	"fmt"
	"strings"
)

func main() {
	var sb strings.Builder
	for i := 0; i < 3; i++ {
		fmt.Fprintf(&sb, "n%d;", i)
	}
	fmt.Println(sb.String(), sb.Len())
}
```

```output
n0;n1;n2; 9
```

```notes
9 = "A zero Builder is ready to use."
11 = "`&sb` is an `io.Writer`."
13 = "`Len` is in bytes."
```

## convert.go

```go
package main

import (
	"bytes"
	"fmt"
)

func main() {
	s := "go"
	b := []byte(s)
	b[0] = 'G'
	var buf bytes.Buffer
	buf.Write(b)
	buf.WriteString("!")
	fmt.Println(s, string(b), buf.String())
}
```

```output
go Go Go!
```

```notes
10 = "A copy of the bytes."
11 = "Changes the copy, not `s`."
14 = "A Buffer takes bytes and strings alike."
```

## incident_concat_loop.log

{{quiz:c3-incident-1}}

# The strings package

- `Split` and `Fields` cut text in different ways.
- `Cut` splits once around a separator.
- Comparing text takes more care than `==`.

## ideia.md

```md
# The strings package
- `strings.Split(s, ",")` cuts at every comma and keeps empty pieces. `strings.Fields(s)` cuts around runs of white space and drops empty ones.
- `strings.Cut(s, "=")` splits around the first separator and also tells you whether it was found. `strings.CutLast` does the same around the last one, from Go 1.27.
- `strings.TrimSpace` removes white space at both ends.
- `==` compares bytes. `strings.EqualFold` ignores case for a comparison of text.
- `strings.NewReplacer` makes several replacements in a single pass.
- See the docs of the `strings` package.
```

```notes
2 = "Empty pieces survive in `Split`."
3 = "Needs Go 1.27 for the last-separator form."
5 = "Use it for names and emails."
```

## split_fields.go

```go
package main

import (
	"fmt"
	"strings"
)

func main() {
	line := "  ana,  bo ,cy  "
	fmt.Printf("%q\n", strings.Split(line, ","))
	fmt.Printf("%q\n", strings.Fields(line))
	key, rest, found := strings.Cut("key=value=more", "=")
	fmt.Println(key, rest, found)
	fmt.Println(strings.EqualFold("Go", "GO"), strings.TrimSpace(" x "))
}
```

```output
["  ana" "  bo " "cy  "]
["ana," "bo" ",cy"]
key value=more true
true x
```

```notes
10 = "Cuts at every comma."
11 = "Cuts around white space, so the commas stay."
12 = "Cuts once, at the first `=`."
14 = "A case-insensitive comparison."
```

## replacer.go

```go
package main

import (
	"fmt"
	"strings"
)

func main() {
	r := strings.NewReplacer("<", "&lt;", ">", "&gt;")
	fmt.Println(r.Replace("<b>go</b>"))
	dir, file, ok := strings.CutLast("a/b/c.txt", "/")
	fmt.Println(dir, file, ok)
}
```

```output
&lt;b&gt;go&lt;/b&gt;
a/b c.txt true
```

```notes
9 = "Pairs of old and new text, applied in one pass."
11 = "Splits at the last slash (Go 1.27)."
```

## incident_login_case.log

{{quiz:c4-incident-1}}

# Extra: invalid text and Unicode classes

- A string may hold bytes that are not valid UTF-8.
- `range` shows each bad byte as U+FFFD.
- The `unicode` package classifies runes.

## ideia.md

```md
# Invalid text and Unicode classes
- Text from files, networks or old systems may hold bytes that are not valid UTF-8. `utf8.ValidString` tells you.
- `range` over a string yields the replacement character U+FFFD, number 65533, for each bad byte, and moves on one byte.
- `strings.ToValidUTF8` swaps each run of bad bytes for a string of your choice.
- The `unicode` package has `IsLetter`, `IsDigit`, `IsUpper` and more, and they work on runes, so they cover more than ASCII.
- `strings.ToUpper` and `ToLower` also follow Unicode, as `é` becomes `É`.
- Two spellings of the same visible text may differ, such as `é` as one rune or as `e` plus an accent. The module `golang.org/x/text/unicode/norm` normalizes them, and is a separate download.
```

```notes
3 = "Each bad byte becomes one replacement rune."
5 = "Classes work on runes, not bytes."
6 = "Case mapping is Unicode-aware."
```

## invalid.go

```go
package main

import (
	"fmt"
	"strings"
	"unicode/utf8"
)

func main() {
	s := "a\xffb"
	fmt.Println(utf8.ValidString(s), len(s))
	for i, r := range s {
		fmt.Println(i, r)
	}
	fmt.Println(strings.ToValidUTF8(s, "?"))
}
```

```output
false 3
0 97
1 65533
2 98
a?b
```

```notes
10 = "`\\xff` is a byte that is never valid UTF-8."
12 = "The bad byte shows up as 65533."
15 = "Swaps the bad byte for a question mark."
```

## unicode_class.go

```go
package main

import (
	"fmt"
	"strings"
	"unicode"
)

func main() {
	for _, r := range "a1 Z!" {
		fmt.Println(string(r), unicode.IsLetter(r), unicode.IsDigit(r), unicode.IsUpper(r))
	}
	fmt.Println(strings.ToUpper("café"))
}
```

```output
a true false false
1 false true false
  false false false
Z true false true
! false false false
CAFÉ
```

```notes
11 = "Three questions asked of each rune."
13 = "Case mapping reaches the é."
```
