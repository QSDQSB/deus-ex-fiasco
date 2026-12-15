# Review of the evaluation fixtures: amendments

`testing.md`, "Review of the evaluation fixtures", gives the review record and the statuses `cargo prop ledger` prints. A review stamps every document it names, so an edit of `testing.md` makes every review stale, even one that changes nothing a fixture must expect. Amendments to the review procedure are therefore written here, and this file is itself a progress record in the sense below.

## Progress records do not make a review stale

Added 2026-12-15, when an edit of `status.md` made the first review stale.

`specs/phase2/status.md`, `specs/phase2/roadmap.md`, `specs/decisions.md` and this file record progress, decisions and procedure. A review may name them and they are stamped like any other document, but a change to them leaves the review standing: they say nothing a fixture must expect except through the specification (`proposition-language.md`, `integration-contract.md`, `testing.md`) and the fixture files, whose change does make a review stale. Any other document a review names counts.

## Staleness is per subject

Added 2026-12-15, before any fixture a review read was changed.

A review's agreement on a subject rests on the cases it cites, so it lapses only when what those cases rest on changes: a document the review names, other than a progress record; a file it read that is not a fixture (a saved game, say); or the fixture file that holds one of the cited cases, found by the fixture's `id`. A change to another fixture file the review read leaves that subject `VERIFIED`. A finding or a disagreement counts towards `DISPUTED` on the same terms. The build refuses a record that cites a case from a fixture file it does not name.

## A record is checked as it was stamped

Added 2026-12-15, when a fixture author renamed a case an earlier review cites.

The build checks a record's citations (each case exists, in a file the review read) while every file and document it names is as stamped. Once one has changed, a case it cites may have been renamed or removed: the record is then history, its agreements on the changed files have lapsed, and its citations are no longer checked. Its other fields are checked always.
