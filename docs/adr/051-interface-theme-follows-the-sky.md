# 051. The interface's theme is one set of CSS properties, chosen by the sky

- **Status:** Accepted (decided by the Tech Lead under the owner's delegation of 2026-12-22, open to the owner's review)
- **Date:** 2026-12-22

## Context

M4.6 gives the interface two looks, Light and Night. By default they follow the day and night of the world, which the scene already works out from the player's clock (and from `?hour=H` in a debug build). Each screen has its own CSS with its own colours, and the screens move to the new look one task at a time.

## Decision

- **Colours are CSS custom properties** in `styles/tokens.css`, one table per theme. `data-theme="light"` or `"night"` on `<html>` picks the table. New styles use the names and never a colour of their own.
- **Rust chooses the theme with the scene's own rule**, `Fade::is_night`. The hours of dawn and dusk are written only there. `main` sets the theme before it draws anything; after that the scene, which also runs behind the entry and legal pages, tells the page when the sky changes.
- **The player's choice** (automatic, Light or Night) stays in the browser, under `lambdaria.theme.v1`. Storage that is blocked, empty or holds an unknown word means automatic. The control on the screen comes in M4.6 Task 10.
- **A test reads `tokens.css`** and measures every approved pair of colours: at least 4.5:1 for text, 3:1 for outlines and the focus ring.
- **Screens not migrated yet stay as they are.** The rule for `main` in `styles/base.css` gives them the old text colour, font and native controls. Each screen leaves it in its own task, and the last one removes it.

Alternatives that lost: the browser's `prefers-color-scheme`, which can disagree with the sky on the same screen; and drawing the theme from Leptos, which would redraw components for what CSS does alone.

## Consequences

- **Rule:** no new CSS names a colour outside `tokens.css`, and no code compares hours to pick a theme.
- Until the `.wasm` has started, the page has no theme and shows a plain dark background.
- A new pair of colours goes in the test's list along with the CSS that uses it.

## Links

- [Interface plan](../superpowers/plans/ui-refresh.md), decisions U1 and U2, Task 3.
- `crates/client/src/theme.rs`, `crates/client/styles/{tokens,base}.css`.
