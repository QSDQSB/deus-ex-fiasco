# Representative statements

How classes of statements are read into the language of `proposition-language.md`, with what each reading assumes and how it evaluates. The classes, not the sentences, are the point: a statement nobody listed should be expressible by composing the same primitives.

The propositions here are written in a shorthand for reading; the language itself is the JSON of `proposition-language.md` §2. In the shorthand:

- `type(x)`, `alignment(x)`, `character(x)` are `typeOf`, `alignmentOf`, `characterOf` with `basis: actual`, `at: now`; another basis or time is written out, `alive(x, dawn 2)`.
- `{x | P}` is `filter x in allPlayers where P`; `{x in S | P}` filters S.
- `Demons` is `{x | type(x) = Demon}`, and likewise `Minions`, `Townsfolk`, `Outsiders`.
- `dist(a, b)` is `seatDistance`; `#S` is `count`; `seat(x)` is `seatOf`.

## Mapping conventions

A mapper, human or machine, reads a statement under these conventions, and the benchmark's accepted readings follow them. They are conventions of this project for reading natural language, recorded in D-arch-mapping-conventions; they are not rules of the game, and the owner may change any of them. Whenever a convention picks a reading, the rendering shows the Storyteller what was picked.

| # | Words | Reading |
| --- | --- | --- |
| C1 | "is the Demon", "is evil", "is the Imp", with no qualifier | The actual character type, alignment or character, now |
| C2 | "thinks they are", "believes they are" | Basis `perceived` |
| C3 | "registers as" | Basis `registered`, which needs a determination. A mapper is not given the determinations, so it reports the determination as an unresolved reference and the Storyteller supplies it |
| C4 | "claims to be", "said they were" | Not expressible: a claim is a social event (`claimed` is reserved) |
| C5 | "player 3", "3号玩家", "seat 3" | The player whose seat number is 3. A name refers to the player with that display name. No such player, or more than one, is an unresolved reference |
| C6 | "the Demon", "a Minion", "an Outsider" | The character type. A character's own name ("the Imp") is that character |
| C7 | "The Demon is …" with a singular type | `exists` over the players of that type. The reading does not say there is exactly one: with no such player it is `FALSE`, with two it holds if either fits. The owner's ruling, 2026-12-14: this is the reading; it is not offered as ambiguous |
| C8 | "alive", "living", "dead", with no qualifier | Actually alive or dead, now |
| C9 | "next to", "adjacent", "neighbours" | `dist = 1`, counting every seat, alive or dead, as D61 does for the engine. "Living neighbours" is not expressible (`ringDistance` is reserved) |
| C10 | "distance between" | `dist`: the fewest steps in either direction |
| C11 | "exactly n", "at least n", "at most n" | `=`, `>=`, `<=` on a count; but "at least one", "some", "there is a" are `exists`, and "no", "none" are `not exists`. The two are equal when everything is known and differ when it is not: a count needs every membership, a quantifier only a witness. A bare numeral ("two players are evil") is ambiguous between exactly and at least |
| C12 | "or" | Inclusive. "but not both" is composed with `and` and `not` |
| C13 | "yesterday", "last night", "earlier" | Turned into explicit moments from the public phase. Said on day N, "yesterday" is day N − 1 and the night after it, night N (D-arch-proposition-time-words). Where a word fits more than one moment that could differ (the dawn of yesterday, the dusk at which last night began), the statement is ambiguous. A sentence that names the end of a day ("the end of yesterday", “昨天结束时”) is unsupported: the language has no such moment |
| C14 | A named set the Storyteller declared ("the players who raised a hand on the last nomination") | `group` of that name. A set nobody declared is an unresolved reference. A mapper never invents a group or a fact, and never infers a personal attribute. A fact or group says only what really happens in the game, never a claim or an attribute with no bearing on it (D-arch-proposition-facts-in-the-game) |
| C15 | "all … are not …" | In English, ambiguous between "none is" and "not all are". In Chinese the two are said differently and neither is ambiguous: “都不” is "none is" (`not exists`), “不都” and “并非都” are "not all are" (`not forAll`). The owner's ruling, 2026-12-14. A sentence that is ambiguous in one language and not in the other is two benchmark items, one per language |

## The classes

### 1. Identity of one player

> Player 3 is the Demon. / 3号玩家是恶魔。

- **Reading:** `type(p3) = Demon`.
- **Assumes:** C1 (actual, now), C5, C6.
- **Evaluates:** `TRUE` or `FALSE` from the actual character and the script's type table. If the context does not hold the player's character, `UNKNOWN` with `MISSING_FACT`.
- **Not the same as:** `type(p3, registered for d) = Demon`, which is about one determination and may be `DECISION_REQUIRED`; `type(p3, perceived) = Demon`, what the player thinks.
- **Paraphrases:** "The Demon is player 3" (same proposition by C7 only if read as identity of that one player: `exists x in Demons where x = p3`, which is equivalent); negation "Player 3 is not the Demon" is `not (type(p3) = Demon)`.

### 2. Counting with a filter

> Exactly two living players are evil. / 恰好有两名存活玩家是邪恶的。

- **Reading:** `#{x | alive(x) and alignment(x) = Evil} = 2`.
- **Assumes:** C1, C8, C11.
- **Evaluates:** `count` is strict: if one player's alignment is unknown and that player is alive, the count is `UNKNOWN`, not the count of the others. A dead player of unknown alignment does not matter, since `FALSE and UNKNOWN` is `FALSE`.
- **Bare numeral:** "Two living players are evil" is ambiguous (C11): `= 2` or `>= 2`.

### 3. A relation between two filtered sets

> At least one Minion is adjacent to a Townsfolk. / 至少有一名爪牙与一名镇民相邻。

- **Reading:** `exists m in Minions where exists t in Townsfolk where dist(m, t) = 1`.
- **Assumes:** C1, C6, C9: seats of dead players count; types are actual.
- **Evaluates:** `FALSE` when there is no Minion or no Townsfolk (an empty `exists`).

### 4. Comparing two players

> Players 1 and 4 have the same alignment. / 1号和4号玩家阵营相同。

- **Reading:** `alignment(p1) = alignment(p4)`.
- **Evaluates:** strict: if either alignment is unresolved, so is the result, even though "the same" might seem guessable.

### 5. Nested Boolean structure

> The Demon occupies an even-numbered seat, or at least one of players 1, 2, 4 and 6 is a Minion.
> 恶魔坐在偶数号座位上，或者1号、2号、4号、6号玩家中至少有一人是爪牙。

- **Reading:** `(exists d in Demons where seat(d) mod 2 = 0) or (exists x in {p1, p2, p4, p6} where type(x) = Minion)`.
- **Assumes:** C7 for "the Demon"; C12 inclusive or; the seat number is the one the game config records.
- **Evaluates:** Kleene: if the second disjunct is `TRUE`, the whole is `TRUE` even if the Demon's seat cannot be established, and the unresolved part is reported as absorbed.

### 6. Aggregates over pairs, with an empty case

> The minimum circular seat distance between a Demon and a Minion is smaller than the minimum distance between two distinct Outsiders.
> 恶魔与爪牙之间的最小座位距离，小于两名不同外来者之间的最小距离。

- **Reading:** `(min d in Demons of (min m in Minions of dist(d, m))) < (min a in Outsiders of (min b in {y in Outsiders | y != a} of dist(a, b)))`.
- **Assumes:** C10; actual types; every seat counts.
- **Evaluates:** with fewer than two Outsiders the right side is a minimum over an empty set: `UNDEFINED`, issue `EMPTY_AGGREGATE`. It is not false and not "infinitely far". Likewise with no Demon or no Minion.

### 7. Two moments

> At least one player who was alive yesterday is dead today. / 至少有一名昨天还活着的玩家今天已经死亡。

- **Ambiguous (C13).** During day N, "alive yesterday" fits two moments that can differ:
  - the dawn of yesterday: `exists x in allPlayers where alive(x, dawn N−1) and not alive(x, now)`;
  - the dusk of night N, when last night began: `exists x in allPlayers where alive(x, dusk N) and not alive(x, now)`.
  A player executed yesterday is in the first reading and not in the second. A mapper offers both.
- **"Yesterday" is a span, the language names moments.** Said on day N, "yesterday" is day N − 1 and night N (D-arch-proposition-time-words); the two readings are the moments of that span the language names. A sentence that names the end of a day ("alive at the end of yesterday", “昨天结束时存活”) has no reading and is declined as unsupported: the language has no moment for the end of a day, and `dusk N` is not offered in its place. (Until 2026-12-15 it was read as `dusk N`; the owner withdrew that reading.)
- **Evaluates:** each `at` is resolved to a log entry on this snapshot's branch, and the result records which. On day 1 there is no yesterday: a mapper declines rather than name a day 0, which is `INVALID_TIME`. A context that keeps no history answers `UNKNOWN`, `HISTORY_UNAVAILABLE`.

### 8. An externally supplied group

> At least one of the players who raised a hand on the last nomination is evil. / 上一次提名时举手的玩家中至少有一人是邪恶的。

- **Reading:** `exists x in group "raised-hand-last-nomination" where alignment(x) = Evil`, if the Storyteller declared that group (C14). A group says only what really happens in the game; one for an attribute with no bearing on it, such as who wears a hat, is not declared (D-arch-proposition-facts-in-the-game).
- **Evaluates:** from the group as supplied. With a group marked incomplete, a known evil member makes it `TRUE`; if every player who is or may be a member is known not to be evil it is `FALSE`; otherwise it is `UNKNOWN`, since someone unlisted who is evil may have raised a hand. With no such group supplied, `UNKNOWN`, `MISSING_GROUP`.
- **Never:** inferred from names, pictures or anything else. If no such group is declared, the mapper reports an unresolved reference.

### 9. Information the engine does not have

> Player 2 whispered with player 5 before nominations. / 2号玩家在提名前与5号玩家私聊过。

- **Not mechanical.** The engine records no conversation, and the absence of a record is not evidence that none took place.
- **Reading:** `fact "p2-whispered-with-p5"`, only if the Storyteller declared and supplied such a fact. Otherwise the mapper declines: it does not invent a fact name.
- **Evaluates:** the supplied value, or `UNKNOWN` with `MISSING_EXTERNAL_FACT`. Never `FALSE` for want of a record.
- **Time.** In version 0.1 a fact has none. The owner decided that a fact will record when it happened, and be `UNKNOWN` before that (D-arch-proposition-facts-in-the-game); that is version 0.2, not built.

### 10. Registration-sensitive

> Player 4 registers as evil to the Seer's reading tonight. / 今晚在先知的查验中，4号玩家被当作邪恶。

- **Reading:** `alignment(p4, registered for d) = Evil`, where d is that determination; the mapper reports d as an unresolved reference, and the Storyteller picks it from the determinations of the game (C3).
- **Evaluates:** the decided registration; `DECISION_REQUIRED` with the options while the Storyteller has not decided; `UNKNOWN` where nothing was asked yet; `UNDEFINED`, `NOT_APPLICABLE`, for a player the determination does not concern. Never the actual alignment in its place.
- **Never:** a registered value with no determination. "Player 4 registers as evil" in general is not a proposition.

### 11. Ambiguous or unsupported

| Statement | Outcome | Why |
| --- | --- | --- |
| "Two players are Minions." / "有两名玩家是爪牙。" | ambiguous | C11: exactly two, or at least two |
| "All the Outsiders are not dead." | ambiguous | C15 |
| "The evil team is winning." / "邪恶阵营占优。" | unsupported | A judgement, not a state of the game |
| "Player 3 claimed to be the Washerwoman." / "3号玩家自称是洗衣妇。" | unsupported | C4, `claimed` |
| "The Poisoner poisoned player 2 last night." | unsupported | History of events (`poisoned` is reserved) |
| "Bob is the Demon." with no player named Bob | unresolvedReference | C5 |
| "The Demon's living neighbours are both good." | unsupported | C9, `ringDistance` |
| "Player 3 will die tonight." | unsupported | The future is not a state |

## Deliberately difficult cases

These are worth a fixture or a benchmark item each.

- **Vacuous truth.** "Every Outsider is alive" with no Outsider in play is `TRUE` (`forAll` over the empty set). "The Outsider is alive" read by C7 is an `exists` and is `FALSE`. The two sentences differ exactly here.
- **Negation over an unknown.** "It is not the case that player 2 is evil", with player 2's alignment unknown, is `UNKNOWN`, not `TRUE`.
- **A settled disjunct beside an undefined one.** `TRUE or (1 mod 0 = 0)` is `TRUE`, with the undefined part absorbed.
- **Double negation and De Morgan.** `not (A and B)` and `(not A) or (not B)` are different trees with the same verdict in every context; the benchmark's probes should score them as equivalent.
- **Same verdict, different meaning.** "Exactly one Minion is alive" and "at least one Minion is alive" agree whenever one Minion lives; only a probe with two living Minions tells them apart.
- **A dead player's seat.** "Players 2 and 4 are neighbours" with player 3 dead between them is `FALSE` under C9.
- **A registered and an actual value side by side.** `alignment(p4, registered for d) = alignment(p4)` is a proposition about whether a determination shows the truth, and is `DECISION_REQUIRED` while d is open.
- **A reference that is valid in form and wrong for the game.** A proposition naming `p9` in a seven-player game is refused by validation; it is not `FALSE`.
