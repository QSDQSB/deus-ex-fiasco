# Writing fixtures

A fixture is evidence that a rule is implemented correctly. It is only worth something if its expectations come from somewhere other than the implementation. `specs/testing-standard.md` has the format; this is how to keep the evidence honest.

- **Derive expectations from the source.** Read the registry entry and the passage it cites, work the case by hand, and write down what must happen. Put that reasoning and the citation in `provenance.basis`.
- **Do not read the implementation or run the engine to find out what to expect.** If you did either, the fixture is a regression case: set `provenance.independent: false`. It is still useful, but it never verifies a rule.
- **List every event and every pending decision** of each accepted step. An expectation that names only the interesting event lets an unexpected one through.
- **Where the rules give discretion, assert the constraint, not one answer.** Check that the pending decision offers exactly the legal options, then choose one and check its consequences. Write a separate fixture for another option if its consequences differ.
- **Cover the rejections.** An input the rule forbids must be refused and leave the game unchanged; the runner checks the second half for you.
- **Record assumptions.** Anything you had to assume that the source does not state goes in `assumptions`. If the assumption decides the outcome, the rule is probably an `UNRESOLVED_RULING`: say so instead of writing the fixture.
- **A fixture that disagrees with the engine is not wrong for that reason.** Recheck it against the source. Change it only if the source says it is wrong, and say what you misread.

Fixtures for rules that are not implemented yet are welcome and are the normal order of work. They report `UNSUPPORTED` and do not fail the build until the rule claims an implementation.

Assert through events, pending decisions and the ruleset's view, written in the names and fields of the script's vocabulary (`vocabulary.rs` and the files under `vocabulary/`). Those files are the only part of a ruleset a fixture author reads. Internal state is not visible to a fixture at all.
