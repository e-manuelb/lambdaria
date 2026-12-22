# First repeated seal

Goes with the island **CPython, Performance & Data**.

Each parcel that passes the gate has a seal, an integer. Write
`first_repeat(seals)` that returns the first seal that shows up for a second
time, reading the list from the start. If no seal repeats, return `None`.

In `[5, 8, 8, 5]` the answer is `8`: its second appearance comes before the
second `5`.

The list can have 100,000 seals, and the tests must still finish within the
time limit. Think about what each lookup costs.
