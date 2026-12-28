# 053. The battle's stage is one drawing module that knows no rule

- **Status:** Accepted (decided by the Tech Lead under the owner's delegation of 2026-12-22, open to the owner's review)
- **Date:** 2026-12-22

## Context

Three screens show a fight seen from behind the player: the boss battle (M4.6), the group battle (M8) and the code review duel (M6). They share the camera, the room and the way a blow lands. They differ in who stands on each side, in the rules and in the texts.

## Decision

- **One module draws the stage:** `crates/client/src/render/battle_stage/`. It is given plain data (`Scene`): the size, day or night, who stands where, what is happening and since when. It never sees a message of the server, a translation key or the page.
- **The far side is an enum:** a boss or a player. **The near side is one to four players.** Nobody, or a fifth player, is refused when the near side is made (`Near::new` answers `None`), so the screen decides what to show instead of the stage dropping someone in silence.
- **Layout and moments are pure functions,** tested on the host. Only `painter` touches a canvas.
- **The layout also returns places:** where the life plates, the name tags, the balloon, the close button and the two damage numbers ("-1", "-25") go. The screens draw those as HTML and repeat no number.
- **A place can be `None`.** The plates and the close button always have one. A tag, the balloon or a damage number gets one only where there is free room, wide enough to read. Otherwise the screen hangs nothing on the stage and says it in its panel, or lets the plate's bar say it.
- **A short stage has the phone's arrangement,** whatever its width: under 300 px high it is a phone held sideways. `is_phone` answers it for the module and for the screens.
- **Every figure is drawn at a whole number of device pixels per art pixel,** the nearest to the reference's size and never less than one.
- **The room is the arena's.** `floors::stone_wall` draws the same wall, with the same banners, for the arena's map and for the stage. The room is kept in an offscreen canvas per size and per day or night, four at most.
- **Moments go in steps and are functions of the time since they began.** Under reduced motion only the final state is drawn, and no other frame is asked for.

Alternatives that lost: one stage per screen, which would copy the layout three times; and a stage that reads the battle's state, which would tie the group battle and the duel to the boss battle's messages.

## Consequences

- **Rule:** the stage takes no rule, text or message. A screen turns its state into a `Scene`.
- **Rule:** a screen places its HTML with the returned places, never with numbers of its own.
- **Known limit:** beside a boss, four near players stand closer than their own width on phones under about 400 px, and about half a body apart at 320 px. Some of their tags are then `None`. On a stage under 300 px high they keep almost their whole width: the last one stands before the boss's feet, and only that one can lose the tag at 360 px.
- The marks of the group battle (the ring of the one in turn, who has answered) are the group battle's own, drawn over the stage.
- The boss battle is the first screen that uses it (Task 16B), so the release build has the module since then. The debug sheet (`?bossSheet&stage`) still shows it by itself.

## Links

- [Interface plan](../superpowers/plans/ui-refresh.md), decision U9, Tasks 16A and 16B.
- Pictures: [alone](../images/m4-6/battle-stage/alone-computer.png), [phone](../images/m4-6/battle-stage/phone.png), [four players with the places outlined](../images/m4-6/battle-stage/four-computer-places.png), [a blow](../images/m4-6/battle-stage/blow-group.png).
- [ADR 024](024-top-down-view.md), [ADR 037](037-client-wasm-size-ceiling.md).
