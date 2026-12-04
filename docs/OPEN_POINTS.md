# Open Points

What is open, with what it would cost and what it would change. An item leaves for `docs/ADRs/` or the implementation
plan once decided.

---

## Every read copies the ballot out (2026-12-04)

A query is a command like any other: `process(command)` takes `&mut self`, numbers a receipt and reports the call to
the observer ([P1-ADR-OneEntryPointOneOutput](ADRs/P1-ADR-OneEntryPointOneOutput.md),
[P1-ADR-EveryCallIsObserved](ADRs/P1-ADR-EveryCallIsObserved.md)). So `ShowBallot` answers with a `BallotRecord`
built afresh -- the electorate, the thresholds and every choice with its bytes and its voters -- and a caller that
needs one choice's voters pays for the whole ballot, every time it asks.

**Where it was measured.** IBFT moved its vote tally onto Cartel 0.7.0 (`etheram-ibft`, branch `restructure`,
2026-12-04). Its tally answers a key's voters and whether they reach the quorum through `ShowBallot`. Measured by
`cargo stingy4rust` over a seven-node in-memory cluster, a hundred blocks, against the tally it replaced:

| | allocations | bytes allocated | run peak |
|---|---|---|---|
| Cartel 0.7.0, as IBFT first used it | +96% | +5.4% | +2.2% |
| after IBFT's own share went | +38% | +2.2% | +2.2% |
| and a read that borrows the books | +20% | +1.1% | +2.2% |

IBFT's share was its own: it asked for an answer to every vote it never read, and read a key two or three times
where once does; both went the same day. The last row was a throwaway prototype: a `&self` method answering one
choice's voters by reference, beside `process`, and nothing else changed. Across IBFT's other profiles the same:
+28% to +38% allocations as things stand, +15% to +20% with a borrowing read.

**What would answer it, and what each would change:**

1. **A read that borrows the books** -- one choice's voters, or its count, by reference, outside `process`. It takes
   about half of what remains. It is a call that is neither numbered nor observed: it amends
   `P1-ADR-OneEntryPointOneOutput` and `P1-ADR-EveryCallIsObserved`, and the specification with them. Replay is
   untouched, since a read changes nothing in the books, but the log no longer shows what was asked.
2. **A choice looked up by its bytes** -- the books' map keyed so that `&[u8]` finds a choice -- so a read does not
   allocate a `Choice` to ask with, and a vote's choice is not cloned on its way in (`process` clones it today). It
   changes no decision: a choice stays opaque bytes, compared byte by byte
   ([P1-ADR-AChoiceIsOpaqueBytes](ADRs/P1-ADR-AChoiceIsOpaqueBytes.md)).
3. **For the peak** -- untouched by both above, since it is what the books hold, not what a read copies: each open
   ballot keeps its own electorate and thresholds, so a node with many ballots open, as a partitioned one has, holds
   that many copies (IBFT's partition profile: run peak +12.7%). Sharing an electorate between the ballots that hold
   an identical one keeps [P1-ADR-TheElectorateTravelsWithTheBallot](ADRs/P1-ADR-TheElectorateTravelsWithTheBallot.md):
   each ballot is still counted against the electorate it opened with.

The owner's to decide: 1 is a specification change, 2 and 3 are not.
