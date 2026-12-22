+++
title = "JSON with encoding/json"
npc = "Master Delfina Envelope"
hello = [
  "Everything on the wire arrives as text. My job is to open the envelope and check what came inside.",
  "One field too many or too few looks small, until the day it costs a lot.",
]
after = "Seal checked. You know what goes into the JSON, what is refused on the way in and what changed in version 2."

[techniques.reject-unknown-json-fields]
name = "Reject unknown JSON fields"
desc = "Use `DisallowUnknownFields` on the `Decoder`: a wrong name becomes a 400 instead of being ignored."

[techniques.omitzero-for-optional-fields]
name = "`omitzero` for optional fields"
desc = "`omitzero` leaves out the zero value of a type, structs such as `time.Time` included, which `omitempty` keeps."
+++

# Marshal and Unmarshal

- Exported fields only.
- Tags give the JSON name.
- `omitzero` handles structs.

## ideia.md

```md
# Marshal and Unmarshal
- `json.Marshal(v)` returns bytes; `json.Unmarshal(b, &v)` fills a pointer.
- Only exported fields, the capitalized ones, go into the JSON.
- The `json:"name"` tag renames the field; `json:"-"` leaves it out.
- `omitempty` leaves out `false`, `0`, `""`, a nil pointer and an empty collection, but not a struct.
- `omitzero` leaves out the zero value of the type, even a zero `time.Time`.
- See the post "JSON and Go".
```

```notes
3 = "Capitals are Go's visibility rule."
5 = "A struct is never empty to `omitempty`."
```

## order_json.go

```go
package main

import (
	"encoding/json"
	"fmt"
)

type Order struct {
	ID     int      `json:"id"`
	Items  []string `json:"items"`
	note   string
	Secret string `json:"-"`
}

func main() {
	b, err := json.Marshal(Order{ID: 7, Items: []string{"coffee"}, note: "x", Secret: "s"})
	fmt.Println(string(b), err)

	var p Order
	err = json.Unmarshal([]byte(`{"id":9,"items":["bread"]}`), &p)
	fmt.Println(p.ID, p.Items, err)
}
```

```output
{"id":7,"items":["coffee"]} <nil>
9 [bread] <nil>
```

```notes
11 = "Lowercase: package `json` cannot see it."
12 = "Never goes into the JSON."
20 = "The `&` is required."
```

## omit.go

```go
package main

import (
	"encoding/json"
	"fmt"
	"time"
)

type Delivery struct {
	Empty time.Time `json:"empty,omitempty"`
	Zero  time.Time `json:"zero,omitzero"`
	Note  string    `json:"note,omitempty"`
}

func main() {
	b, _ := json.Marshal(Delivery{})
	fmt.Println(string(b))
}
```

```output
{"empty":"0001-01-01T00:00:00Z"}
```

```notes
10 = "`time.Time` is a struct: `omitempty` keeps it."
11 = "Here the zero value disappears."
```

## trap_json.go

{{quiz:c1-trap-1}}

## incident_dates.log

{{quiz:c1-incident-1}}

# Decoding requests

- A `Decoder` reads the body.
- Unknown fields pass by default.
- A number in `any` is a `float64`.

## ideia.md

```md
# Decoding requests
- `json.NewDecoder(r.Body).Decode(&v)` reads one JSON value from the stream into `v`.
- By default an unknown field is ignored and a missing field keeps its zero value.
- `dec.DisallowUnknownFields()` turns a wrong name into an error.
- Names also match without exact case: `Name` accepts `"NAME"`.
- Decoding into `any` makes every number a `float64`, exact for integers only up to 2^53.
- `dec.UseNumber()` keeps the text as a `json.Number`.
- Missing and zero look the same; a pointer tells them apart.
```

```notes
3 = "This is where a typo slips through."
6 = "2^53 is about nine quadrillion."
```

## read_body.go

```go
package main

import (
	"encoding/json"
	"fmt"
	"strings"
)

type Account struct {
	Name string `json:"name"`
	Age  *int   `json:"age"`
}

func read(body string, strict bool) {
	dec := json.NewDecoder(strings.NewReader(body))
	if strict {
		dec.DisallowUnknownFields()
	}
	var c Account
	err := dec.Decode(&c)
	fmt.Println(c.Name, c.Age != nil, err)
}

func main() {
	read(`{"name":"Rui","agee":30}`, false)
	read(`{"name":"Rui","agee":30}`, true)
}
```

```output
Rui false <nil>
Rui false json: unknown field "agee"
```

```notes
11 = "A pointer: nil means missing."
17 = "Without this the wrong name is ignored."
```

## numbers.go

```go
package main

import (
	"encoding/json"
	"fmt"
	"strings"
)

func main() {
	const body = `{"id":9007199254740993}`

	var a map[string]any
	json.Unmarshal([]byte(body), &a)
	fmt.Printf("%T %.0f\n", a["id"], a["id"])

	dec := json.NewDecoder(strings.NewReader(body))
	dec.UseNumber()
	var b map[string]any
	dec.Decode(&b)
	fmt.Printf("%T %v\n", b["id"], b["id"])
}
```

```output
float64 9007199254740992
json.Number 9007199254740993
```

```notes
10 = "One more than 2^53."
14 = "The last digit is lost."
```

## incident_field.log

{{quiz:c2-incident-1}}

## incident_id.log

{{quiz:c2-incident-2}}

# Your own format

- `MarshalJSON` picks the text.
- `type` names the message.
- `RawMessage` delays parsing.

## ideia.md

```md
# Your own format
- A type that implements `MarshalJSON() ([]byte, error)` chooses its own JSON.
- `UnmarshalJSON([]byte) error` goes the other way and needs a pointer receiver (the `json.Unmarshaler` interface).
- For a union of messages, add a `type` field and keep the rest in a `json.RawMessage`.
- Read `type` first, then decode the payload into the matching type.
- An unknown `type` is an error, not an empty value.
- The same idea in Lambdaria's Rust: the versioned envelope in `crates/shared/src/protocol.rs`.
```

```notes
3 = "With a value receiver the change is lost."
4 = "`RawMessage` keeps the bytes unparsed."
```

## message.go

```go
package main

import (
	"encoding/json"
	"fmt"
)

type Envelope struct {
	Type string          `json:"type"`
	Data json.RawMessage `json:"data"`
}

type Say struct {
	Text string `json:"text"`
}

func open(b []byte) (string, error) {
	var e Envelope
	if err := json.Unmarshal(b, &e); err != nil {
		return "", err
	}
	switch e.Type {
	case "say":
		var f Say
		err := json.Unmarshal(e.Data, &f)
		return f.Text, err
	default:
		return "", fmt.Errorf("unknown type %q", e.Type)
	}
}

func main() {
	fmt.Println(open([]byte(`{"type":"say","data":{"text":"hello"}}`)))
	fmt.Println(open([]byte(`{"type":"fly","data":{}}`)))
}
```

```output
hello <nil>
 unknown type "fly"
```

```notes
10 = "The bytes are kept for later."
22 = "The tag picks the type."
```

# encoding/json in Go 1.27

- `json` runs on v2.
- `json/v2` is stricter.
- Error texts may change.

## ideia.md

```md
# encoding/json in Go 1.27
- In Go 1.27, `encoding/json` uses the `json/v2` implementation underneath and keeps the old behavior.
- Error texts may differ, so do not compare messages in tests.
- The new package `encoding/json/v2` has different defaults.
- It refuses a name repeated in one object; the old `json` keeps the last one.
- It refuses invalid UTF-8; the old one swaps in the replacement character.
- A field name matches only when upper and lower case are identical.
- See the "Go 1.27 Release Notes".
```

```notes
2 = "Same behavior, new engine."
4 = "Two readings of one body are a risk."
```

## duplicates.go

```go
package main

import (
	"encoding/json"
	jsonv2 "encoding/json/v2"
	"fmt"
)

type Payout struct {
	Amount int `json:"amount"`
}

func main() {
	b := []byte(`{"amount":10,"amount":9000}`)

	var a, c Payout
	errA := json.Unmarshal(b, &a)
	errC := jsonv2.Unmarshal(b, &c)
	fmt.Println("v1:", a.Amount, errA == nil)
	fmt.Println("v2:", c.Amount, errC == nil)
}
```

```output
v1: 9000 true
v2: 10 false
```

```notes
18 = "v2 returns an error here."
19 = "The old one kept the last value."
```

## invalid_utf8.go

```go
package main

import (
	"encoding/json"
	jsonv2 "encoding/json/v2"
	"fmt"
)

func main() {
	b := []byte("\"a\xffb\"")

	var a, c string
	errA := json.Unmarshal(b, &a)
	errC := jsonv2.Unmarshal(b, &c)
	fmt.Printf("v1: %q %v\n", a, errA == nil)
	fmt.Printf("v2: %q %v\n", c, errC == nil)
}
```

```output
v1: "a�b" true
v2: "" false
```

```notes
10 = "The byte `0xff` is not valid UTF-8."
```

# Extra: validate and version

- Decoding does not validate.
- New fields are optional.
- A `v` names the version.

## ideia.md

```md
# Extra: validate and version
- Well-formed JSON can still break a rule: validate after decoding.
- Gather the problems into one error and answer 422 with them.
- To change the format without breaking old clients, only add optional fields.
- A version field lets the server handle older formats.
- An old client that ignores new fields survives the change; a strict one does not.
```

## validate.go

```go
package main

import (
	"errors"
	"fmt"
)

type Booking struct {
	Room   string
	Guests int
}

func (r Booking) Validate() error {
	var errs []error
	if r.Room == "" {
		errs = append(errs, errors.New("room is required"))
	}
	if r.Guests < 1 {
		errs = append(errs, errors.New("guests must be at least 1"))
	}
	return errors.Join(errs...)
}

func main() {
	fmt.Println(Booking{}.Validate())
	fmt.Println(Booking{Room: "A", Guests: 2}.Validate())
}
```

```output
room is required
guests must be at least 1
<nil>
```

```notes
21 = "With no problems, `Join` returns nil."
```

## versions.go

```go
package main

import (
	"encoding/json"
	"fmt"
)

type Notice struct {
	V     int    `json:"v"`
	Text  string `json:"text"`
	Color string `json:"color,omitzero"`
}

func main() {
	var old Notice
	json.Unmarshal([]byte(`{"v":1,"text":"hi"}`), &old)
	b, _ := json.Marshal(old)
	fmt.Println(old.V, string(b))
}
```

```output
1 {"v":1,"text":"hi"}
```

```notes
11 = "A new version 2 field: optional."
```
