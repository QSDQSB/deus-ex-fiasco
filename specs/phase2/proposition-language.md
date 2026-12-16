# The proposition language and its evaluation semantics

Phase II, version 0.1. This is the normative definition of what a proposition is, when it is valid, how it is rendered, and what it evaluates to. The implementation (`crates/propositions`) follows this file; where they differ, this file is right and the code is a defect. Fixtures for the evaluator are derived from this file alone (`testing.md`).

The decisions behind it are D-arch-proposition-ast, D-arch-proposition-outcomes and D-arch-semantic-context in `specs/decisions.md`. `architecture.md` in this directory gives the reasons and the boundaries; `examples.md` works representative statements.

What is implemented and what is only reserved is said in each section and summarised in §10.

## 1. What a proposition is

A proposition is a finite tree of operators, written as JSON. Every node is an object with an `op` key that names the operator and exactly the fields that operator takes; an unknown field is refused. A proposition contains no code, no free text that is interpreted, and no reference to anything but:

- players, characters and determinations by their ids in the game's vocabulary (§3);
- moments of the game's history (§5.2);
- externally supplied facts and player groups, by name (§5.5).

A proposition says nothing about how it was obtained. One written by hand, one produced by a mapper and one read from a file are the same thing, and all are untrusted until validated (§4).

## 2. Sorts and operators

Every expression has exactly one sort.

| Sort | Values |
| --- | --- |
| `Bool` | true, false |
| `Int` | 64-bit signed integers |
| `Player` | a player of the game |
| `Players` | a finite set of players of the game |
| `Character` | a character of the game's script |
| `CharacterType` | `Townsfolk`, `Outsider`, `Minion`, `Demon` |
| `Alignment` | `Good`, `Evil` |

A proposition is an expression of sort `Bool` with no free variable.

Variables are bound by `filter`, `exists`, `forAll`, `min`, `max` and `sum`, range over the players of a set, and always have sort `Player`. A variable name is 1 to 32 ASCII letters, digits and `_`, starts with a letter, and is not the id of a player of the game. A binder may not reuse the name of a variable already in scope.

A fact or group name is 1 to 64 characters, each an ASCII letter, a digit, `-`, `_` or `.`. The ids of a vocabulary (§3) have the same form. The names are restricted so that a rendering (§7) cannot be made to read as a different proposition.

`CharacterType` has the four types a script's own characters have. Travellers and Fabled are outside this version: a game with one cannot be given as a vocabulary yet (`integration-contract.md`).

### 2.1 Operators

`P`, `S`, `B`, `I` stand for sub-expressions of sort `Player`, `Players`, `Bool`, `Int`.

| `op` | Fields | Sort | Meaning |
| --- | --- | --- | --- |
| `bool` | `value` | Bool | The literal |
| `int` | `value` | Int | The literal |
| `player` | `id` | Player | The player with that id |
| `character` | `id` | Character | The character with that id |
| `characterType` | `value` | CharacterType | The literal |
| `alignment` | `value` | Alignment | The literal |
| `var` | `name` | Player | The player the nearest enclosing binder of that name is ranging over |
| `allPlayers` | (none) | Players | Every player of the game, alive or dead |
| `players` | `ids` | Players | Exactly the listed players; no id twice; may be empty |
| `group` | `name` | Players | The externally supplied group of that name (§5.5) |
| `filter` | `var`, `in`: S, `where`: B | Players | The players of `in` for whom `where` holds |
| `characterOf` | `player`: P, `basis`, `at` (§2.3) | Character | The player's character, on that basis, at that moment |
| `typeOf` | `player`: P, `basis`, `at` | CharacterType | The player's character type |
| `alignmentOf` | `player`: P, `basis`, `at` | Alignment | The player's alignment |
| `alive` | `player`: P, `basis`: `actual` or `apparent`, `at` | Bool | Whether the player is alive |
| `seatOf` | `player`: P | Int | The player's seat number, as the game config records it |
| `seatDistance` | `a`: P, `b`: P | Int | The fewest steps around the circle between the two (§5.4) |
| `in` | `player`: P, `set`: S | Bool | Whether the player is in the set |
| `exists` | `var`, `in`: S, `where`: B | Bool | At least one player of `in` satisfies `where` |
| `forAll` | `var`, `in`: S, `where`: B | Bool | Every player of `in` satisfies `where` |
| `count` | `of`: S | Int | How many players the set has |
| `min`, `max` | `var`, `in`: S, `of`: I | Int | The least, greatest value of `of` over the players of `in` |
| `sum` | `var`, `in`: S, `of`: I | Int | The sum of `of` over the players of `in` |
| `arith` | `fn`: `add`, `sub`, `mul` or `mod`; `left`: I, `right`: I | Int | Integer arithmetic (§5.4) |
| `compare` | `cmp`: `eq`, `ne`, `lt`, `le`, `gt` or `ge`; `left`, `right` | Bool | `eq` and `ne` take two expressions of the same sort, which may be Int, Player, Character, CharacterType or Alignment; the others take two Int |
| `not` | `of`: B | Bool | Negation |
| `and`, `or` | `of`: a list of two or more B | Bool | Conjunction, disjunction (inclusive) |
| `fact` | `name` | Bool | The externally supplied fact of that name (§5.5) |

There is no operator for a particular question. "Is the Demon", "is evil", "are neighbours" and "exactly two" are compositions: `typeOf … eq Demon`, `alignmentOf … eq Evil`, `seatDistance … eq 1`, `count … eq 2`.

### 2.2 Basis

`characterOf`, `typeOf` and `alignmentOf` take a `basis` that says which of the things the project keeps apart (`CLAUDE.md`, "Keep different things different") is meant. It is never defaulted.

| `basis` | Meaning | Allowed in |
| --- | --- | --- |
| `"actual"` | What the player actually is | all three |
| `"perceived"` | What the player thinks they are | `characterOf`, `typeOf` |
| `{ "registered": { "for": "<determination id>" } }` | What the player registers as for that one determination (§5.3) | all three |

`alive` takes `"actual"` (actually alive) or `"apparent"` (appears alive to the table). Being dead and appearing dead are different facts.

What a player has claimed is not a basis in this version. A claim is a social event, known only as far as it was recorded; it is reserved (§10).

### 2.3 Time

`alive` takes an `at`, and so do `characterOf`, `typeOf` and `alignmentOf` on basis `actual` or `perceived`. It is never defaulted. On basis `registered` there is no `at`, and writing one is refused: a registration belongs to its determination, which happened when it happened (§5.3).

| `at` | Meaning |
| --- | --- |
| `"now"` | The snapshot the proposition is evaluated against |
| `{ "dawn": N }` | The state just after the log entry at which day N began, N ≥ 1 |
| `{ "dusk": N }` | The state just after the log entry at which night N began, N ≥ 1 |
| `{ "entry": S }` | The state just after entry S of the game's log; entries are numbered from 0, and an S that is not a non-negative integer is not a tree of the language (`MALFORMED`) |

`dawn` and `dusk` are resolved by the context on the branch of the snapshot being evaluated, and the result records the log entry each resolved to (§6). Each names one entry and nothing after it: what is announced or decided after day N begins is not part of `dawn` N, and the end of a day is not the `dusk` of the next night. `entry` is the exact form: a log position never repeats, on any branch. It may name a point in the middle of a resolution, where the game never rested; a context that cannot say what held there answers that it does not hold that history (§5.2).

`now` is the snapshot, so the same proposition evaluated against a later snapshot is about a later moment. A proposition that is kept (a confirmed reading of something a player said) is kept with `now` replaced by the `entry` it was confirmed at; that step belongs to whoever keeps it and is not implemented in this version (`roadmap.md`). Words such as "yesterday", "last night" and "earlier" are not time references: a mapper turns them into one of the forms above, and where more than one is plausible it reports the statement as ambiguous (`architecture.md`).

Seats and the set of players do not vary with time in this version.

## 3. Vocabulary

A proposition is validated and evaluated against a vocabulary, which the context supplies:

- the players: id, seat number, display name;
- the script: its id, and each of its characters with its character type;
- the determinations that exist in this game: id and a label.

The players and the script are public. The determinations are not (a label may reveal who holds an ability), so a mapper is given only the public part, and whoever calls it may add the determinations they choose to disclose.

A vocabulary is the snapshot's: a determination that has not arisen by this snapshot is not in it, and a proposition that names it is not valid against this snapshot (§4). This differs from a moment that has not been reached, which is a value of a proposition and so a matter for evaluation.

## 4. Validation

Validation is static: it needs the vocabulary and the limits, never the game's facts. Nothing is evaluated unless validation passes, and a proposition that fails validation has no verdict.

Reading the JSON:

| Diagnostic | When |
| --- | --- |
| `MALFORMED` | Not JSON; a node without `op`; a missing, extra or ill-typed field (a missing `at` excepted, which is `INVALID_TIME` below); a field value outside the ones listed (an unknown `cmp`, `fn`, `basis` or form of `at`, an integer outside the 64-bit range); an `op` that is neither defined nor reserved |
| `UNSUPPORTED_CONSTRUCT` | An `op` reserved for a later version (§10); `basis: "perceived"` on `alignmentOf` |

A proposition that cannot be read reports its reading diagnostics alone: its tree is not checked.

Checking the tree:

| Diagnostic | When |
| --- | --- |
| `TYPE_MISMATCH` | An operand of the wrong sort; `eq` or `ne` over different sorts or over Bool or Players; the root is not Bool |
| `UNBOUND_VARIABLE` | A `var` with no enclosing binder of that name. A binder's variable is in scope in its `where` or `of`, not in its own `in`. The form of the name is checked where it is bound, not where it is used |
| `SHADOWED_VARIABLE` | A binder reusing a name in scope |
| `INVALID_NAME` | A variable, fact or group name not of the form of §2 |
| `TOO_FEW_OPERANDS` | `and` or `or` with fewer than two operands |
| `DUPLICATE_PLAYER` | A `players` list naming a player twice |
| `UNKNOWN_PLAYER` | A player id not in the vocabulary |
| `UNKNOWN_CHARACTER` | A character id not in the script |
| `UNKNOWN_DETERMINATION` | A determination id not in the vocabulary |
| `INVALID_TIME` | `dawn` or `dusk` with N = 0; no `at` where one is required; an `at` on basis `registered` |
| `TOO_DEEP` | Nesting deeper than the limit (default 24): the root is at depth 1 and each operand one deeper than its operator. Reported once, at the first node beyond the limit |
| `TOO_LARGE` | More nodes than the limit (default 400), each id of a `players` list counting as one; or, when reading, a text longer than the limit (default 65 536 bytes) |
| `TOO_COSTLY` | Estimated evaluation cost above the limit (default 200 000): the sum over nodes of n^b, where n is the number of players and b the number of binders whose `where` or `of` the node is inside (a binder's `in` is not inside it). The sum saturates instead of overflowing |

Every diagnostic names the node by its path from the root (`/of/0/left`). The diagnostics of a proposition are reported together, not only the first, up to 64 of them, except that a proposition that cannot be read reports only that. JSON nested more than 128 deep cannot be read (`MALFORMED`).

A fact or group name is not checked against anything: an external fact may be supplied later, and until then it is missing (§5.5), not invalid.

## 5. Evaluation

### 5.1 Outcomes

Evaluating a valid proposition against a context gives exactly one verdict.

| Verdict | Meaning |
| --- | --- |
| `TRUE` | It holds |
| `FALSE` | It does not hold |
| `UNKNOWN` | It cannot be established, because a fact it needs is not available |
| `DECISION_REQUIRED` | It cannot be established, because it depends on a human determination that has not been made |
| `UNDEFINED` | It has no truth value: part of it has no defined value in this state |

`UNKNOWN`, `DECISION_REQUIRED` and `UNDEFINED` are the three *unresolved* kinds. None of them is false, and nothing turns one into false. Every expression, not only the root, evaluates to a value of its sort or to one of the three kinds. A set is evaluated player by player: for each player of the game, membership is true, false or unresolved.

Each unresolved leaf produces an *issue* (§6) that says what is missing, pending or undefined.

### 5.2 Moments

`at` is resolved first, by the context:

| The context says | Result |
| --- | --- |
| It is the moment after log entry S | The lookup is made at S |
| That moment has not happened in this history | `UNDEFINED`, issue `MOMENT_NOT_REACHED` |
| Entry S exists but is not on the branch of this snapshot | `UNDEFINED`, issue `MOMENT_NOT_ON_BRANCH` |
| More than one moment of this branch fits | `UNDEFINED`, issue `AMBIGUOUS_MOMENT` |
| The context does not hold the history that would answer | `UNKNOWN`, issue `HISTORY_UNAVAILABLE` |

The evaluator never picks among several moments and never substitutes the present for a moment it cannot resolve.

One context stands for one snapshot of one game, and so for one branch: the active branch at that state version. To evaluate against a branch that was left, a context is built for a snapshot of that branch.

### 5.3 Facts about players

After the moment, the fact is asked of the context, which answers one of:

| The context says | Result |
| --- | --- |
| The value | That value |
| It does not hold this fact | `UNKNOWN`, issue `MISSING_FACT` |
| It depends on a determination the Storyteller has not made, with the options | `DECISION_REQUIRED`, issue `PENDING_DETERMINATION` |
| There is no such fact: the question does not apply | `UNDEFINED`, issue `NOT_APPLICABLE` |

`typeOf` with basis `actual` or `perceived` is the script's character type of the actual or perceived character; if the character is unresolved, so is the type, with the same issue. With basis `registered` it is asked of the context as its own fact, because a player can register as a type without registering as a particular character.

**Registration.** A registered value belongs to one determination: one use of one ability, or one other occasion on which the rules have the Storyteller decide how a player registers. It is not a property of the player, and it has no `at`: the determination is its own moment. A lookup on basis `registered` skips §5.2 and asks the context, which answers for that player and that aspect (character, type or alignment) one of:

| The context says | Result |
| --- | --- |
| What was settled | That value |
| A decision is pending, with the options | `DECISION_REQUIRED`, issue `PENDING_DETERMINATION` |
| Nothing was settled yet, and it may still be | `UNKNOWN`, issue `MISSING_FACT` |
| The determination settles nothing about this player in this aspect | `UNDEFINED`, issue `NOT_APPLICABLE` |

A registered value never falls back to the actual one. Phase I asks a registration only when an outcome depends on it (D65), and records registering as what one is like any other registration (D76); so "was not asked" is not "registers as themself", and a context that answered the actual value would state a registration nobody made. A player who cannot register as anything but what they are still has a registered value only where the determination settled one. The three aspects are separate: a settled character says nothing here about type or alignment unless the context says it too. The evaluator does not decide, does not prefer an option, and does not evaluate "under every option".

### 5.4 Strict operators

`compare`, `arith`, `seatOf`, `seatDistance`, `count`, `min`, `max`, `sum`, and the lookups of §5.3 are strict: they have a value only when everything they need has one.

If anything a strict operator needs is unresolved, the result is unresolved, of kind:

1. `UNDEFINED` if any of them is `UNDEFINED`. For this snapshot that is settled: no fact supplied and no decision made about it can give the operator a value. Its issues are those of the undefined operands only; those of the others are absorbed (§6).
2. Otherwise `UNKNOWN` if any is `UNKNOWN`, otherwise `DECISION_REQUIRED`. Its issues are those of all the unresolved operands.

What each one needs:

- `compare`, `arith`: both operands.
- `count`: the membership of every player.
- `min`, `max`, `sum`: the membership of every player, and the value of `of` for each player who is a member. `of` is not evaluated for a player who is not a member or whose membership is unresolved.

Their values:

- `arith`: `add`, `sub`, `mul` are integer arithmetic; a result outside the 64-bit range is `UNDEFINED`, issue `ARITHMETIC_OVERFLOW`. `mod` with right operand 0 is `UNDEFINED`, issue `MODULO_BY_ZERO`; otherwise it is the remainder r with 0 ≤ r < |right| (so −1 mod 2 is 1). There is no division in this version.
- `count` of the empty set is 0. `sum` over the empty set is 0; a `sum` outside the 64-bit range is `UNDEFINED`, issue `ARITHMETIC_OVERFLOW`, at the `sum`.
- `min` and `max` over the empty set are `UNDEFINED`, issue `EMPTY_AGGREGATE`. An empty aggregate is not 0, not infinity and not false.
- `seatOf` is the seat number in the game config.
- `seatDistance`: order the players by seat number; with n players, and a and b at positions i and j of that order, the distance is min(|i − j|, n − |i − j|). It counts every seat, whether its player is alive or dead; a player's distance to themself is 0. Two players are neighbours exactly when it is 1. Seat numbers need not be consecutive: the distance follows the order, `seatOf` gives the number.

Nested aggregates are strict too: "the minimum over a of the minimum over b of …" is `UNDEFINED` as soon as the inner set is empty for one a. No element is dropped silently.

### 5.5 External facts and groups

`fact` asks the context for a Storyteller-supplied truth value by name. If none was supplied the result is `UNKNOWN`, issue `MISSING_EXTERNAL_FACT`. A fact that was not supplied is never false.

`group` asks for a named set of players. A supplied group says which players are members, which are known not to be, and whether it is complete:

- complete: every player not listed as a member is not a member;
- not complete: a player listed as neither is of unknown membership, issue `INCOMPLETE_GROUP`.

If no group of that name was supplied, every player's membership is `UNKNOWN`, with one issue `MISSING_GROUP`.

Mechanical facts may be complete in a context that supports them. External facts are never assumed complete: only a group marked complete is.

A supplied fact or group says only what really happens in the game, never a claim (D-arch-proposition-facts-in-the-game). That decision also gives a fact the time it happened, for version 0.2; in this version a fact has no time.

### 5.6 Boolean operators

`not`, `and` and `or` follow strong Kleene logic, the same whatever the order of the operands:

- `and` is `FALSE` if any operand is `FALSE`; `TRUE` if every operand is `TRUE`.
- `or` is `TRUE` if any operand is `TRUE`; `FALSE` if every operand is `FALSE`.
- `not` of `TRUE` is `FALSE` and of `FALSE` is `TRUE`; `not` of an unresolved value is unresolved, of the same kind, with the same issues.

Otherwise the result is unresolved, of kind `UNKNOWN` if any operand is `UNKNOWN`, otherwise `DECISION_REQUIRED` if any operand is, otherwise `UNDEFINED`. Its issues are those of all its unresolved operands.

So an operand that settles the result settles it even beside an unresolved one: `FALSE and UNKNOWN` is `FALSE`, `TRUE or UNDEFINED` is `TRUE`. The unresolved operand is still evaluated, and its issues are reported as *absorbed* (§6), so nothing is hidden. The order of the kinds says what to do first: supply the facts; only then is a determination asked, since a fact may make it unnecessary (compare D65, which asks a registration only when the outcome depends on it); `UNDEFINED` is reported only when nothing still open could settle the result otherwise.

A determinate verdict is stable for its snapshot: supplying a missing fact or making a pending determination never changes a `TRUE` to anything else, or a `FALSE` to anything else. A later snapshot is a different question (§6).

### 5.7 Sets and quantifiers

A set is evaluated to a membership for each player of the game, in seat order.

- `allPlayers`: every player is a member.
- `players`: the listed players are members, the others are not.
- `group`: §5.5.
- `filter`: a player's membership is (membership in `in`) `and` (`where` with the variable standing for that player), by §5.6. `where` is not evaluated for a player who is not in `in`.
- `in`: the membership of that player in the set, and nothing else of the set: what is unresolved about another player's membership is neither an issue of the `in` nor absorbed by it.

Quantifiers are the Kleene conjunction and disjunction over the players of the game:

- `exists` is the `or`, over every player p, of (p is in `in`) `and` (`where` for p).
- `forAll` is the `and`, over every player p, of `not` (p is in `in`) `or` (`where` for p).

`where` is not evaluated for a player who is not in `in`. Over the empty set `exists` is `FALSE` and `forAll` is `TRUE`.

## 6. The result

An evaluation returns:

- `verdict`: one of the five of §5.1.
- `snapshot`: the game's history id and the state version (the length of its log) the evaluation was made against. A result is about that snapshot and no other; any later act on the game, a branch or an override included, makes a later state version, and the result does not carry over to it.
- `moments`: each `at` other than `now` that was resolved, an `entry` included, with the log entry it resolved to.
- `issues`: when the verdict is unresolved, the distinct issues it rests on, as §5.4 and §5.6 pass them up. Empty for `TRUE` and `FALSE`.
- `absorbed`: the distinct issues that arose in sub-expressions and did not reach the verdict.
- `sources`: the external facts and groups consulted, each with the provenance the context holds for it.
- `trace`: the tree of evaluated sub-expressions with their values, for explanation.

An issue has a `code`, the unresolved `kind` it causes, the `path` of the node it arose at, a message in English and Chinese, and whichever of these apply:

| Field | On |
| --- | --- |
| `player` | `MISSING_FACT`, `PENDING_DETERMINATION`, `NOT_APPLICABLE`, `INCOMPLETE_GROUP` |
| `aspect`: which fact about the player, one of `character`, `perceivedCharacter`, `type`, `alignment`, `alive`, `apparentlyAlive` | `MISSING_FACT`, `PENDING_DETERMINATION`, `NOT_APPLICABLE` |
| `at`: the time reference as written, `now` included | The four moment codes, and `MISSING_FACT` and `NOT_APPLICABLE` when the lookup had one |
| `determination` | `PENDING_DETERMINATION`, and `MISSING_FACT` and `NOT_APPLICABLE` when the basis was `registered` (which then have no `at`) |
| `options`: the values the Storyteller may choose among, as their ids or names, in the order the context gives them | `PENDING_DETERMINATION` |
| `name`: of the fact or group | `MISSING_EXTERNAL_FACT`, `MISSING_GROUP`, `INCOMPLETE_GROUP` |

The `aspect` is the fact the context was asked: a `typeOf` on basis `actual` asks the `character` (and a `perceived` one the `perceivedCharacter`), since the type follows from it; a `typeOf` on basis `registered` asks the `type`. A moment code (`MOMENT_NOT_REACHED`, `MOMENT_NOT_ON_BRANCH`, `AMBIGUOUS_MOMENT`, `HISTORY_UNAVAILABLE`) names no player: the moment is missing for everyone alike.

| Kind | Codes |
| --- | --- |
| `UNKNOWN` | `MISSING_FACT`, `MISSING_EXTERNAL_FACT`, `MISSING_GROUP`, `INCOMPLETE_GROUP`, `HISTORY_UNAVAILABLE` |
| `DECISION_REQUIRED` | `PENDING_DETERMINATION` |
| `UNDEFINED` | `EMPTY_AGGREGATE`, `MODULO_BY_ZERO`, `ARITHMETIC_OVERFLOW`, `MOMENT_NOT_REACHED`, `MOMENT_NOT_ON_BRANCH`, `AMBIGUOUS_MOMENT`, `NOT_APPLICABLE` |

Two issues are the same issue when they agree in code, player, name, determination, aspect and at; the first path is kept. So a fact that is needed in two places, or for a node evaluated once per player, is one issue. `EMPTY_AGGREGATE`, `MODULO_BY_ZERO` and `ARITHMETIC_OVERFLOW` name no subject, so for them the path is part of the identity: two different nodes that are undefined are two issues, and one node undefined for several bound players is one. `MISSING_GROUP` is one issue per group, with no player.

Which path is first is fixed: a node's operands are evaluated in the order of their fields in §2.1, the operands of `and` and `or` in the order written, and a binder's body for the players in seat order, after its `in`.

`issues` and `absorbed` never share an issue. An issue is absorbed when it arose somewhere and is not among the issues the verdict rests on: under an operand that a Kleene operator did not need (§5.6), or under an operand of a strict operator that was `UNDEFINED` for another reason (§5.4). An issue that reaches the verdict by one path and is dropped on another is in `issues` only. With a `TRUE` or `FALSE` verdict every issue that arose is absorbed.

Evaluation reads the context and changes nothing. The same proposition against the same context always gives the same result, byte for byte.

## 7. Canonical rendering

A valid proposition has one rendering in English and one in Chinese, fixed by its tree. The Storyteller reads it to confirm what a proposition means before it is used. It is meant to be exact, not elegant.

`‹e›` below is the rendering of sub-expression e, wrapped in `(` and `)` unless e is one of: a literal (`bool`, `int`, `player`, `character`, `characterType`, `alignment`), `var`, `allPlayers`, `players`, `group`, `fact`. Players, characters, determinations, facts and groups are shown by id or name, never by display name.

| `op` | English | Chinese |
| --- | --- | --- |
| `bool` | `true`, `false` | `真`, `假` |
| `int` | the decimal number | the decimal number |
| `player` | `player p3` | `玩家 p3` |
| `character` | `the character imp` | `角色 imp` |
| `characterType` | `Townsfolk`, `Outsider`, `Minion`, `Demon` | `镇民`, `外来者`, `爪牙`, `恶魔` |
| `alignment` | `good`, `evil` | `善良`, `邪恶` |
| `var` | the name | the name |
| `allPlayers` | `all players` | `所有玩家` |
| `players` | `the players {p1, p2}` | `玩家 {p1、p2}` |
| `group` | `the group "g"` | `玩家组 "g"` |
| `filter` | `the players x among ‹in› such that ‹where›` | `‹in› 中满足 ‹where› 的玩家 x` |
| `characterOf` | `the ‹basis› character of ‹player› ‹at›`; registered: `the character ‹player› registers as for "d"` | `‹player› ‹at›的‹basis›角色`; registered: `‹player› 针对 "d" 被当作的角色` |
| `typeOf` | `the ‹basis› character type of ‹player› ‹at›`; registered: `the character type ‹player› registers as for "d"` | `‹player› ‹at›的‹basis›角色类型`; registered: `‹player› 针对 "d" 被当作的角色类型` |
| `alignmentOf` | `the actual alignment of ‹player› ‹at›`; registered: `the alignment ‹player› registers as for "d"` | `‹player› ‹at›的实际阵营`; registered: `‹player› 针对 "d" 被当作的阵营` |
| `alive` | `‹player› is actually alive ‹at›`, `‹player› is apparently alive ‹at›` | `‹player› ‹at›实际存活`, `‹player› ‹at›看似存活` |
| `seatOf` | `the seat number of ‹player›` | `‹player› 的座位号` |
| `seatDistance` | `the circular seat distance (every seat counted) between ‹a› and ‹b›` | `‹a› 与 ‹b› 的环形座位距离（计入所有座位）` |
| `in` | `‹player› is among ‹set›` | `‹player› 属于 ‹set›` |
| `exists` | `at least one player x among ‹in› satisfies ‹where›` | `‹in› 中至少有一名玩家 x 满足 ‹where›` |
| `forAll` | `every player x among ‹in› satisfies ‹where›` | `‹in› 中每一名玩家 x 都满足 ‹where›` |
| `count` | `the number of ‹of›` | `‹of› 的人数` |
| `min` | `the minimum over players x among ‹in› of ‹of›` | `对 ‹in› 中的玩家 x，‹of› 的最小值` |
| `max` | `the maximum over players x among ‹in› of ‹of›` | `对 ‹in› 中的玩家 x，‹of› 的最大值` |
| `sum` | `the sum over players x among ‹in› of ‹of›` | `对 ‹in› 中的玩家 x，‹of› 之和` |
| `arith` | `‹left› + ‹right›`, with `-`, `*`, `mod` | the same |
| `compare` | `‹left› = ‹right›`, with `!=`, `<`, `<=`, `>`, `>=` | the same |
| `not` | `not ‹of›` | `并非 ‹of›` |
| `and` | `‹a› and ‹b› and ‹c›` | `‹a› 并且 ‹b› 并且 ‹c›` |
| `or` | `at least one of: ‹a›; ‹b›; ‹c›` | `以下至少一项成立：‹a›；‹b›；‹c›` |
| `fact` | `the fact "f" holds` | `事实 "f" 成立` |

| `basis` | English | Chinese |
| --- | --- | --- |
| `actual` | `actual` | `实际` |
| `perceived` | `perceived` | `自己以为的` |

| `at` | English | Chinese |
| --- | --- | --- |
| `now` | `now` | `当前` |
| `dawn` N | `at the dawn of day N` | `第 N 天黎明时` |
| `dusk` N | `at the dusk of night N` | `第 N 夜黄昏时` |
| `entry` S | `as of log entry S` | `截至日志条目 S 时` |

An empty `players` list is `the players {}` and `玩家 {}`. Example, "player p3 is actually a Demon now":

```json
{ "op": "compare", "cmp": "eq",
  "left": { "op": "typeOf", "player": { "op": "player", "id": "p3" }, "basis": "actual", "at": "now" },
  "right": { "op": "characterType", "value": "Demon" } }
```

renders as `(the actual character type of player p3 now) = Demon` and `(玩家 p3 当前的实际角色类型) = 恶魔`.

Two propositions with the same tree have the same rendering, and the JSON a proposition serialises to, with keys in the order of §2.1, is its canonical form.

The rendering is the only thing a Storyteller sees of a proposition, so two valid propositions with different trees must not render alike. That is why every operand that is not atomic is parenthesised, `and` and `or` take at least two operands and read differently from each other, names and ids have a restricted form, and `or` and `seatDistance` say outright that they are inclusive and circular. It is a design aim that the fixtures test (`testing.md`), not a proved property.

## 8. The semantic context

The evaluator reads the game only through one read-only interface. It has no other access to the engine, and the interface has no operation that changes anything. A context answers for one snapshot:

| Question | Answer |
| --- | --- |
| Which snapshot is this | History id and state version |
| The vocabulary | §3 |
| Which moment is `at` | §5.2 |
| A player's actual character, perceived character, actual alignment, at a moment | §5.3 |
| Whether a player is actually alive, apparently alive, at a moment | §5.3 |
| What a player registers as, in character, type or alignment, for a determination (no moment) | §5.3 |
| An external fact, an external group | §5.5, with provenance |

`integration-contract.md` says how a context is built over the Phase I runtime, and what that needs.

### 8.1 The mock context

Until an adapter exists, and for every fixture, the context is a *scenario*: a file that states a small world outright. It is not derived from any rule and says nothing about the real game, in the way the synthetic ruleset does not.

```yaml
game: mock-1            # history id
stateVersion: 12        # length of the log; every moment's seq is below it
historyComplete: true   # false: a moment this file does not list is not known, instead of not having happened
leftEntries: []         # log entries that exist but are not on this snapshot's branch
script:
  id: mock
  characters: { baker: Townsfolk, hermit: Outsider, thug: Minion, fiend: Demon }
players:                # id, seat, name; seats are distinct
  - { id: p1, seat: 1, name: Ann }
  - { id: p2, seat: 2, name: Bo }
moments:                # ascending seq; the last one is "now"
  - seq: 4
    marks: [{ dawn: 1 }]
    players:
      p1: { character: baker, alignment: Good, alive: true }
      p2: { character: fiend, alignment: Evil, alive: true }
  - seq: 11
    marks: []
    players:
      p1: { character: baker, alignment: Good, alive: false, apparentlyAlive: false, perceivedCharacter: baker }
      p2: { character: fiend, alignment: Evil, alive: true }
determinations:
  - id: seer-n2
    label: { en: "The Seer's ability, night 2", zh: "先知的能力，第 2 夜" }
    registers:
      p2: { alignment: { decided: Good }, type: { open: [Minion, Demon] }, character: unasked }
facts:
  p1-spoke-privately-with-p2: { value: true, source: "Storyteller, day 1" }
groups:
  voted-for-p3: { members: [p1], nonMembers: [], complete: false, source: "Storyteller, day 1" }
```

How a scenario answers:

- **Moments.** `now` is the last moment. `dawn` N or `dusk` N is the moment whose `marks` hold it: one such moment resolves; several are ambiguous; none has not been reached, or with `historyComplete: false` is history the context does not hold. `entry` S is the moment with that `seq`; else an S in `leftEntries` is not on the branch; else an S at or above `stateVersion` has not been reached; else it is history the context does not hold, whatever `historyComplete` says: a scenario lists the moments it has facts for, and an entry below the state version that it does not list exists and is not described.
- **Player facts.** `character`, `alignment`, `alive`, `perceivedCharacter` and `apparentlyAlive` are each optional. A player absent from a moment, or a field absent from a player, is a fact the context does not hold (`MISSING_FACT`). Nothing is filled in: `perceivedCharacter` does not default to `character`, nor `apparentlyAlive` to `alive`.
- **Registration.** Under a determination, each of a player's `character`, `type` and `alignment` is `{ decided: value }` (settled), `{ open: [options] }` (a decision is pending, among those options, which the context gives in the order the scenario lists them) or `unasked` (nothing settled yet, and it may still be: `MISSING_FACT`). For a player the determination does not list, or an aspect it does not list for them, the determination settles nothing: `NOT_APPLICABLE`. Nothing is taken from the player's actual facts.
- **External facts and groups.** As listed, with `source` as their provenance.

`game`, `stateVersion`, `historyComplete`, `script`, `players` and `moments` are required. `leftEntries`, `determinations`, `facts`, `groups`, a moment's `marks` and a group's `nonMembers` may be left out when empty.

A scenario that contradicts itself (a player or seat twice, no moment, a player or character it does not have, moments out of order, a `seq` not below `stateVersion`, a mark that is not `dawn` or `dusk`, a determination twice, a player listed as both member and non-member of a group, an `open` registration with no option, an id or name not of the form of §2) is refused when loaded.

## 9. What the semantics deliberately do not do

- **No default for unknown.** No operator maps an unresolved value to false, to zero or to the empty set.
- **No supervaluation.** A proposition that would be true under every option of a pending determination is still `DECISION_REQUIRED` unless Kleene logic settles it. This is sound and loses some answers; it is revisited only with evidence that it matters.
- **No inference.** The evaluator computes forward from the facts it is given. It does not deduce a missing fact from the others, however obvious.
- **No judgement of statements.** A proposition is not a player's statement. Whether what a player said means a given proposition is confirmed by the Storyteller, and what follows mechanically from its truth is the engine's.

## 10. Implemented and reserved

Implemented in version 0.1: everything in §2 to §8.

Reserved: these `op` names are recognised and refused with `UNSUPPORTED_CONSTRUCT`, so that a mapper or a file that uses them learns that the language does not have them yet, instead of that it made a mistake.

| Reserved `op` | For |
| --- | --- |
| `union`, `intersection`, `difference` | Set algebra (expressible today with `filter` and `in`) |
| `div` | Integer division, once its rounding is decided |
| `implies` | Implication (expressible today with `or` and `not`) |
| `clockwiseDistance`, `ringDistance` | Directed distance, and distance counted over a subset such as the living players |
| `poisoned`, `drunk`, `abilityWorks`, `hasAbility` | Ability-related facts |
| `claimed` | What a player has claimed, as recorded |
| `nominated`, `voted`, `executed`, `died` | Events of the history and their order |
| `externalInt` | An externally supplied number |

A new primitive is added when a statement of the benchmark cannot be composed from the existing ones and the missing piece is general. It is never added to answer one statement.
