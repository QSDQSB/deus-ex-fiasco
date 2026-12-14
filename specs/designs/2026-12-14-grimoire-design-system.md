# The grimoire's design system

The look and the rules behind it, for every screen of the Storyteller's grimoire (`apps/grimoire/web`). It extends D39 (the dashboard's inks, Playfair Display, Barlow and one brass accent) and records what the second pass (2026-12-14) learned from a reference app the owner likes: its reasoning, not its look. `web/style.css` declares the palette below in `:root` under the same names; a colour that is not in it needs a line here first.

## What the page is for

A Storyteller runs a live game at a table, in a dim room, with players waiting. The page must let them see the state of the game at a glance, do the next step in a click, and show a player what they need to know. Everything below serves that.

## Principles

1. **Informative.** Every mark answers a question the Storyteller has during play: who is this, what is on them, when do they wake, whose turn is it, what was said. A mark that answers nothing is removed.
2. **Nothing explained twice.** If the board already shows it, the card does not say it; if the prompt names the player, no "asked of" line follows; if every seat is a legal choice, no seat is marked as one. Words are for what cannot be drawn.
3. **The table is the interface.** The seats get the screen. Tools float small at the edges (the header card, the decision card, the side tabs) and fold away. Nothing is in a fixed panel the board has to share.
4. **State lives where it belongs.** Night order, reminders, death and the vote sit on or beside the token they belong to, as on a physical grimoire. A list is a second view, never the only one.
5. **One focal point.** At any moment one thing is most important, and it is the brightest, most saturated thing on screen: at night the seat whose turn it is (ring, moonlight, the rest dimmed), in the card the prompt and its main button. Atmosphere never competes with it.
6. **Figure over ground.** The ground is cool, dark and low in contrast (the painted town, the night). The objects (tokens, discs, cards) are warm or bright. Information is always on an object, never on the ground.
7. **One meaning per colour, bound to one kind of mark.** See the palette: a hue means one thing as a disc, one thing as a ring, one thing as a halo. A new meaning gets a new colour or a new mark, never a reused one.
8. **Efficient.** The next step is one click from where the eye already is: seats are clicked on the board, the main button is the most prominent control, showing a player what they learn is one button. On a phone every control is at least 44 px tall.
9. **Legible on texture.** Text over parchment, paint or noise is black with a white halo (`--halo`), or white on a dark disc. It must read at arm's length in a dim room.
10. **Made, not decorated.** Texture (parchment stains, the printed rim, ink hatching) makes the objects feel real; it never carries meaning and never sits behind small text without a halo. All art is original (D49 covers only the character icons).
11. **Both languages are equal** (D31). Every string ships in English and Chinese; layouts fit the longer of the two (labels shrink to fit or wrap, never clip).
12. **The page decides nothing.** It draws the engine's view and committed events; a player is shown only what the engine has committed, or what a pending delivery confirmation asks the Storyteller to show (so it is shown before "Shown" is confirmed, never after).

To review a change, ask of every element: what question does it answer, is it said elsewhere already, and is it the brightest thing only when it is the most important?

## Palette

| Name | Value | Role | Mark |
| --- | --- | --- | --- |
| `--ground` | `#0b0d14` | the night the table sits in | page ground, under the painting |
| `--panel` | `rgba(13,15,24,.9)` | floating tools | cards, drawers, sheets |
| `--line`, `--line-2` | `#2a2e3f`, `#3b3f55` | separation | borders, rules |
| `--ink`, `--ink-2`, `--ink-3` | `#ece6d8`, `#bdb6a6`, `#8c8678` | text on panels: primary, secondary, quiet | text |
| `--parchment`, `--parchment-edge` | `#ecdfbf`, `#b39463` | the objects on the table | token face |
| `--sepia` | `#5a3512` | print on parchment | rim ornament |
| `--letter` + `--halo` | `#0d0905` + white | words on texture | token names, reminder labels |
| `--brass`, `--brass-2` | `#c9a86a`, `#e5cb92` | **act**: the main action, a selection, focus, the phase title | button fill, outline, title |
| `--first` | `#2a58b8` | **first night's order** | numbered disc |
| `--other` | `#b0242d` | **other nights' order** | numbered disc |
| `--off` | `#5d5d63` | **does not apply now** | the same disc, greyed |
| `--plum` | `#4b2558` | **a reminder on the grimoire** | disc with a black rim |
| `--turn` | `#a2309f` | **whose turn it is now** | ring, light, the strip's current step |
| `--alarm` | `#e06c5a` | **the engine stopped, or someone is about to die** | banner, block mark |
| `--good`, `--evil` | `#7fa3c9`, `#d0614f` | alignment | faint halo round a token |
| `--told`, `--actual`, `--public` | `#8fb3d9`, `#a58bc9`, `#c9a86a` | log channels (D92) | log dot; a told reminder's rim |
| `--townsfolk` … `--demon` | `#6fa3e0`, `#7fd0e0`, `#e8915c`, `#e2554a` | character types | counts in the header |

Shades of a meaning colour are mixed from it (`color-mix`), never new hexes: a badge is its colour lit at the top and darkened at the bottom.

The painting stays in the ground's family: blue-greys from `#b9c3d1` to `#232a37`, with warm window light (`#f0b25a`) only at night. Day lightens it; night darkens it by filter. Neither ever reaches the parchment's warmth.

## Type

| Face | Stack | Use |
| --- | --- | --- |
| Display | Playfair Display, Songti SC | the script name, the phase, sheet titles |
| Interface | Barlow, PingFang SC | every control and running text |
| Figure | Didot, Bodoni 72 | counts and big numbers |
| Brush | Apple Chancery, Weibei SC, Xingkai SC | character names on tokens, and nothing else |
| Mono | ui-monospace, Menlo | rule ids only |

Sizes: 12, 13, 15 (body), 18 (card titles), 23 (sheet titles); token names and badges scale with the token. Sentence case everywhere; no all-caps labels.

## Shape, space, motion

- Radius: 8 px for controls and small boxes, 10 px for cards and sheets, round for tokens, discs and badges. Nothing else.
- Cards sit 12 px from the window's edges; the side tabs take 40 px at the right.
- Tokens are sized from the room between neighbours (circle, oval, or a tall oval on a phone); reminders sit beside their token toward the centre, clear of the plaque.
- Motion answers the Storyteller (opening a drawer, folding the card, night falling over 1.2 s), never decorates. Fog drifts slowly; under reduced motion everything rests.

## Showing a player

The player screen (Show to player) is the one place the page speaks to a player, not the Storyteller. It fills the window, black, with one message in large type in the current language: an instruction (choose a player), or what the engine has committed them to learn or asks, in a pending delivery confirmation, to have shown to them (a number, yes or no, a character, one of two players, their Demon and fellow Minions, a new character). It never shows who the player is or anything beyond the delivered information, lists seats in seat order so that order reveals nothing, and closes on any tap or key.
