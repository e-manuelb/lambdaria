# Water skin

Goes with the island **Objects, Memory & Types**.

Write the class `WaterSkin`. All amounts are integers, zero or more.

- `WaterSkin(capacity)` creates an empty skin. It has the attributes
  `capacity` and `level` (how much water is inside, `0` at the start).
- `fill(amount)` pours water in, never going above the capacity, and returns
  how much actually went in.
- `drink(amount)` takes water out, never going below zero, and returns how
  much actually came out.
- Two skins are equal (`==`) when they have the same capacity and the same
  level. A skin is never equal to something that is not a `WaterSkin`.
