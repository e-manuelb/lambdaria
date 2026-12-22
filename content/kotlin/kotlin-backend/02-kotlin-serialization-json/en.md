+++
title = "JSON with kotlinx.serialization"
npc = "Master Pia Tern"
hello = [
  "Welcome to the sorting room. Every message that comes through that door is a letter in an envelope, and a letter nobody can read is a lost letter.",
  "Let me show you how to turn objects into JSON and back, how to let the format grow without breaking old readers, and how to tell a loud error from a silent one.",
]
after = "Good. Give new fields a default, name each kind of message, and ignore unknown keys only when you mean to."

[techniques.give-new-fields-a-default]
name = "Give new fields a default"
desc = "A field added to a message that old senders do not know is read from their JSON as missing. With a default, the old message still decodes. Without one, decoding fails and every old client breaks."

[techniques.one-discriminator-for-many-messages]
name = "One discriminator for many messages"
desc = "When one channel carries several kinds of message, put them under a sealed type and give each a stable `@SerialName`. The JSON then names its kind in one field, and the reader picks the right class."

[techniques.ignore-unknown-keys-on-purpose]
name = "Ignore unknown keys on purpose"
desc = "`ignoreUnknownKeys` lets a reader accept fields from a newer sender. Turn it on where that is the plan, such as the version header, and know that a typo in a key is then ignored too, with no error."
+++

# @Serializable and Json

- `@Serializable` makes a class readable from JSON and writable to it.
- `Json.encodeToString` writes text, and `decodeFromString` reads it back.
- A class without the annotation fails when you try to write it.

## ideia.md

```md
# @Serializable and Json
- `@Serializable` on a class asks the compiler plugin to write its serializer. The plugin runs while the code compiles, so no reflection is needed at run time.
- `Json.encodeToString(value)` turns the object into JSON text. The keys are the property names, in the order of the constructor.
- `Json.decodeFromString<T>(text)` reads the text into a `T`. The type argument says what to build.
- A text with a wrong type, such as a string where a number goes, throws a `SerializationException`.
- Every property of the class must be serializable too: numbers, strings, lists, and other `@Serializable` classes.
- A class without the annotation compiles, but writing it throws a `SerializationException`: no serializer was found.
- See the Kotlin docs, "Serialization".
```

```notes
2 = "The plugin writes the serializer when the code is compiled."
3 = "Property names become keys, in constructor order."
4 = "The type argument tells the reader what to build."
```

## parcel.kt

```kotlin
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.Json

@Serializable
data class Parcel(val id: Int, val label: String, val kilos: Double)

fun main() {
    val parcel = Parcel(7, "tea", 1.5)
    val text = Json.encodeToString(parcel)
    println(text)
    val back = Json.decodeFromString<Parcel>(text)
    println(back)
    println(back == parcel)
}
```

```output
{"id":7,"label":"tea","kilos":1.5}
Parcel(id=7, label=tea, kilos=1.5)
true
```

```notes
4 = "The annotation is what makes `Parcel` serializable."
9 = "Text out: property names are the keys."
11 = "Text in: the type argument says what to build."
```

## plain.kt

```kotlin
import kotlinx.serialization.SerializationException
import kotlinx.serialization.json.Json

data class Crate(val id: Int)

fun main() {
    try {
        println(Json.encodeToString(Crate(3)))
    } catch (e: SerializationException) {
        println(e.message?.lines()?.first())
    }
}
```

```output
Serializer for class 'Crate' is not found.
```

```notes
4 = "No `@Serializable` here."
8 = "The code compiles, and the call throws."
10 = "The first line of the message names the class."
```

## incident-shipment.log

{{quiz:c1-incident-1}}

# Json settings and defaults

- `Json { ... }` builds a reader and writer with its own rules.
- A property with a default can be missing from the text.
- By default an unknown key is an error.

## ideia.md

```md
# Json settings and defaults
- `Json { ... }` builds a configured `Json`. The plain `Json` object has the strict defaults.
- By default, a key in the text that the class does not know throws. `ignoreUnknownKeys = true` skips it instead.
- A property with a default value, such as `note: String? = null`, may be missing from the text. The default fills it in.
- By default, a property equal to its default is left out when writing. `encodeDefaults = true` writes it anyway.
- `explicitNulls = false` leaves a `null` out when writing, and reads a missing nullable key as `null`.
- A new field with a default is the safe way to grow a message: old text still decodes.
- `ignoreUnknownKeys` also hides a typo in a key. The field you meant to send is skipped with no error.
- See the Kotlin docs, "Serialization".
```

```notes
3 = "Strict by default: an unknown key throws."
4 = "A default makes the key optional."
5 = "Writing leaves out values equal to their default."
8 = "The leniency that helps also hides mistakes."
```

## settings.kt

```kotlin
import kotlinx.serialization.SerializationException
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.Json

@Serializable
data class Order(val id: Int, val item: String, val note: String? = null, val express: Boolean = false)

val lenient = Json { ignoreUnknownKeys = true }
val full = Json { encodeDefaults = true; explicitNulls = false }

fun main() {
    val text = """{"id":1,"item":"lamp","giftWrap":true}"""
    try {
        Json.decodeFromString<Order>(text)
    } catch (e: SerializationException) {
        println("strict: refused")
    }
    println("lenient: " + lenient.decodeFromString<Order>(text))
    println(Json.decodeFromString<Order>("""{"id":2,"item":"kettle"}"""))
    val order = Order(3, "vase")
    println(Json.encodeToString(order))
    println(Json { encodeDefaults = true }.encodeToString(order))
    println(full.encodeToString(order))
}
```

```output
strict: refused
lenient: Order(id=1, item=lamp, note=null, express=false)
Order(id=2, item=kettle, note=null, express=false)
{"id":3,"item":"vase"}
{"id":3,"item":"vase","note":null,"express":false}
{"id":3,"item":"vase","express":false}
```

```notes
8 = "Unknown keys are skipped, not refused."
9 = "Write the defaults, but leave `null` out."
14 = "The plain `Json` refuses `giftWrap`."
19 = "`note` and `express` come from their defaults."
21 = "Equal to the default, so left out."
22 = "Now the defaults are written, with `null`."
23 = "Defaults written, the `null` left out."
```

## incident-ignored.log

{{quiz:c2-incident-1}}

# Sealed polymorphism

- A sealed type can carry several kinds of message on one channel.
- Each kind has a `@SerialName`, and a field of the JSON names it.
- An unknown name is an error, not a guess.

## ideia.md

```md
# Sealed polymorphism
- A `@Serializable sealed interface` with `@Serializable` cases lets one JSON channel carry many kinds of message.
- The JSON gets an extra key that names the case. By default it is `type`, and `classDiscriminator = "kind"` renames it.
- `@SerialName("move")` fixes the name of a case. Without it, the name is the full class name, and renaming the class breaks old senders.
- Reading as the sealed type builds the right case from the name. An unknown name throws a `SerializationException`.
- The name is written only when the static type is the sealed one. Encoding a `Move` as a plain `Move` leaves it out.
- A `when` over the sealed type must still list every case.
- See the Kotlin docs, "Serialization".
```

```notes
3 = "One key tells which case is in the text."
4 = "The name belongs to the wire, not to the class."
6 = "The name is written only for the sealed static type."
```

## commands.kt

```kotlin
import kotlinx.serialization.SerialName
import kotlinx.serialization.SerializationException
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.Json

@Serializable
sealed interface Command

@Serializable @SerialName("move")
data class Move(val dx: Int, val dy: Int) : Command

@Serializable @SerialName("say")
data class Say(val text: String) : Command

@Serializable @SerialName("wave")
data object Wave : Command

val wire = Json { classDiscriminator = "kind" }

fun describe(c: Command): String = when (c) {
    is Move -> "move by ${c.dx},${c.dy}"
    is Say -> "say ${c.text}"
    Wave -> "wave"
}

fun main() {
    val all: List<Command> = listOf(Move(1, 0), Say("hi"), Wave)
    val text = wire.encodeToString(all)
    println(text)
    for (c in wire.decodeFromString<List<Command>>(text)) println(describe(c))
    println(wire.encodeToString(Move(2, 2)))
    try {
        wire.decodeFromString<Command>("""{"kind":"dance"}""")
    } catch (e: SerializationException) {
        println("unknown kind")
    }
}
```

```output
[{"kind":"move","dx":1,"dy":0},{"kind":"say","text":"hi"},{"kind":"wave"}]
move by 1,0
say hi
wave
{"dx":2,"dy":2}
unknown kind
```

```notes
7 = "The sealed type is the channel's whole vocabulary."
9 = "The name on the wire, fixed apart from the class."
18 = "The key that names the case is now `kind`."
23 = "No `else`: every case is listed."
31 = "Static type `Move`: no `kind` is written."
33 = "A name no case has is an error."
```

## incident-rename.log

{{quiz:c3-incident-1}}

# Versioned messages

- Wrap each message in an envelope with a version number.
- Read the version first, then the message.
- A newer sender and an older reader must both keep working.

## ideia.md

```md
# Versioned messages
- An envelope is `{"v": 2, "msg": {...}}`: a version next to the payload. The reader can look at `v` before it trusts the rest.
- A small class with only `v` reads the header. With `ignoreUnknownKeys` it skips `msg`, so a version it does not know still reports its number.
- Then read the whole envelope as the type of that version. A newer version is refused with a clear answer, not a parse error.
- Adding a field with a default is compatible: old senders omit it, and the default fills it in.
- Adding a field with no default is not: every old message now fails with a missing field.
- Removing or renaming a field breaks readers too. Add the new one, keep the old one for a while, and bump the version when it cannot be done.
- Compare the versioned envelope in `crates/shared/src/protocol.rs`, where `decode` reads the version first and then the message (ADR 002).
- See the Kotlin docs, "Serialization".
```

```notes
3 = "The header class sees only the version."
5 = "A default keeps old messages readable."
6 = "A required new field breaks every old sender."
```

## envelope.kt

```kotlin
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.Json

@Serializable
data class Envelope<T>(val v: Int, val msg: T)

@Serializable
data class Header(val v: Int)

@Serializable
data class Join(val name: String, val lang: String = "en")

@Serializable
data class JoinOld(val name: String)

val json = Json { ignoreUnknownKeys = true }

fun readJoin(text: String): String {
    val header = json.decodeFromString<Header>(text)
    if (header.v > 2) return "version ${header.v} is too new"
    val join = json.decodeFromString<Envelope<Join>>(text).msg
    return "${join.name} speaks ${join.lang}"
}

fun main() {
    println(readJoin("""{"v":1,"msg":{"name":"Ana"}}"""))
    println(readJoin("""{"v":2,"msg":{"name":"Bo","lang":"pt"}}"""))
    println(readJoin("""{"v":3,"msg":{"name":"Cy","mood":"calm"}}"""))
    val sent = json.encodeToString(Envelope(2, Join("Di", "fr")))
    println(sent)
    println(json.decodeFromString<Envelope<JoinOld>>(sent).msg)
}
```

```output
Ana speaks en
Bo speaks pt
version 3 is too new
{"v":2,"msg":{"name":"Di","lang":"fr"}}
JoinOld(name=Di)
```

```notes
8 = "The header class knows only the version."
11 = "`lang` has a default, so version 1 text still decodes."
16 = "The reader skips what it does not know."
20 = "A newer version gets a clear answer."
31 = "The old reader drops `lang` without a word."
```

## trap-field.kt

{{quiz:c4-trap-1}}

# Extra: content negotiation in Ktor

- The `ContentNegotiation` plugin turns JSON into objects at the route.
- `call.receive<T>()` reads the body, and `call.respond(value)` writes one.
- A test can call the route in-process, with no port.

## ideia.md

```md
# Extra: content negotiation in Ktor
- `install(ContentNegotiation) { json() }` teaches the server to read and write JSON with kotlinx. The `Json` it uses can be passed in.
- `call.receive<NewParcel>()` reads the body into the class. A body that does not fit becomes a 400 reply.
- `call.respond(value)` writes the object as JSON and sets the content type.
- `Content-Type: application/json` on the request is what picks the JSON converter.
- `testApplication` runs the module in-process, and its `client` calls routes by path. The client needs its own `ContentNegotiation` to send objects.
- Use the same `@Serializable` classes on both sides, so a field changed in one place changes everywhere.
- See the Ktor docs, "Content negotiation and serialization".
```

```notes
2 = "The server converts with kotlinx JSON."
3 = "A bad body ends as a 400, not a crash."
6 = "The test client has its own plugin to send objects."
```

## negotiation.kt

```kotlin
import io.ktor.client.call.body
import io.ktor.client.plugins.contentnegotiation.ContentNegotiation as ClientJson
import io.ktor.client.request.get
import io.ktor.client.request.post
import io.ktor.client.request.setBody
import io.ktor.http.ContentType
import io.ktor.http.HttpStatusCode
import io.ktor.http.contentType
import io.ktor.serialization.kotlinx.json.json
import io.ktor.server.application.install
import io.ktor.server.plugins.contentnegotiation.ContentNegotiation
import io.ktor.server.request.receive
import io.ktor.server.response.respond
import io.ktor.server.routing.get
import io.ktor.server.routing.post
import io.ktor.server.routing.routing
import io.ktor.server.testing.testApplication
import kotlinx.coroutines.runBlocking
import kotlinx.serialization.Serializable

@Serializable
data class NewParcel(val label: String, val kilos: Double)

@Serializable
data class Stored(val id: Int, val label: String, val kilos: Double)

fun main() = runBlocking {
    testApplication {
        application {
            install(ContentNegotiation) { json() }
            routing {
                post("/parcels") {
                    val body = call.receive<NewParcel>()
                    call.respond(HttpStatusCode.Created, Stored(1, body.label, body.kilos))
                }
                get("/parcels/1") {
                    call.respond(Stored(1, "tea", 1.5))
                }
            }
        }
        val client = createClient { install(ClientJson) { json() } }
        val created = client.post("/parcels") {
            contentType(ContentType.Application.Json)
            setBody(NewParcel("lamp", 2.0))
        }
        println(created.status)
        println(created.body<Stored>())
        println(client.get("/parcels/1").headers["Content-Type"])
        val bad = client.post("/parcels") {
            contentType(ContentType.Application.Json)
            setBody("""{"label":"lamp"}""")
        }
        println(bad.status)
    }
}
```

```output
201 Created
Stored(id=1, label=lamp, kilos=2.0)
application/json
400 Bad Request
```

```notes
30 = "One line installs the JSON converter."
33 = "The body becomes a `NewParcel`."
34 = "The reply is written as JSON, with a status."
41 = "The test client needs its own converter to send objects."
46 = "The route answered 201."
48 = "The content type was set by `respond`."
53 = "A body missing `kilos` is a 400, not a 500."
```
