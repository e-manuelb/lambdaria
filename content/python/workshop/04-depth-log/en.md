# Depth log

Goes with the island **Errors & Context Managers**.

A sounding log is a list of strings, one per line. Write `read_depths(lines)`
that returns the depths as a list of integers, in order.

- A line is valid when `int(line)` accepts it.
- A blank line (empty or only spaces) is skipped.
- For any other line, raise `BadLine`, already defined in the starting code.
  Its `number` is the position of the line in the list, counting from `1`
  and including blank lines.
- Raise it `from` the `ValueError` that `int` raised, so the original cause
  is kept.
