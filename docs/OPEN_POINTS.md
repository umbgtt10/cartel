# Open Points

What is open, with what it would cost and what it would change. An item leaves for `docs/ADRs/` or, once built, for
the changelog and `docs/history/`.

---

## What a consumer's run still allocates in Cartel (2026-12-13)

Measured again through IBFT and Raft on 0.9.0: a quarter of IBFT's allocations in a hundred blocks, and nearly all
of Raft's in Cartel are the commit index's watermark. `docs/ALLOCATIONS-PLAN.md` turns it into four tracks:

- K1, a ballot opened with one copy of each list;
- K2, a measure and a claim without their working copies;
- K3, the books' open ballots in a sorted list;
- K4, a choice's voters counted, the count-only form item 4 below foresaw.

Agreed 2026-12-13, every question answered as recommended: the four ship together as 0.10.0.

**0.11.0 (2026-12-15).** K5, a closed ballot's books kept for the next opening (`docs/ALLOCATIONS-PLAN.md`,
section 8): Cartel's own four allocations a ballot gone in a run that closes its ballots as it goes. Through IBFT,
a hundred blocks: 85,694 allocations to 80,150, the peak 0.2% higher.

**Left open, the owner's: an opening that carries no lists.** What remains of a ballot in IBFT's run is the quorum's
answer, two lists that released vectors fix, and the `OpenBallot` command's own two lists: IBFT copies its electorate
and its one threshold into every opening, 2,800 allocations a hundred blocks. The command owns them and is observed
whole once answered, so the books cannot take them. A command opening a ballot over the electorate and thresholds of
the books' last opening, say, would carry none; it is a specification addition, a command with rows of its own.
Nothing asks for it yet beyond these 2,800.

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

**Measured again, line by line (2026-12-06).** A heap profiler (dhat) over the same load, a hundred blocks on seven
nodes, once IBFT's last copies of its own had gone (`etheram-ibft` f6f29c0b: a vote copied whole
for a second try only a ballot's first vote needs, and a choice made only to compare with). Cartel makes 57,186 of the
run's 145,702 allocations, 39%; IBFT's side 8% more, the commands it hands Cartel. What Cartel allocates, by the
line that does it:

| what | allocations | how many |
|---|---|---|
| `ShowBallot`'s record: the electorate, the thresholds, the tally, and each choice and its voters | 33,060 | five a read, 6,612 reads |
| `process` copying a vote's choice | 8,712 | one a vote processed: 7,312 votes, 1,400 tried again once their ballot opened |
| opening a ballot: its electorate and thresholds kept, and the repeats looked for in each | 8,400 | six a ballot, 1,400 ballots |
| counting: a ballot's first choice and voter, and the quorum's answer when reached | 5,600 | four a ballot |
| `ListBallots` | 1,400 | one a clearing |

The read is 58% of it, the vote's copy 15%.

**What would answer it, and what each would change:**

1. **A read that borrows the books -- set aside while 4 serves
   ([P1-ADR-OneChoicesVotersAreAQueryOfTheirOwn](ADRs/P1-ADR-OneChoicesVotersAreAQueryOfTheirOwn.md)).** One choice's
   voters, or its count, by reference, outside `process`. It takes about half of what remains. It is a call that is
   neither numbered nor observed: it amends `P1-ADR-OneEntryPointOneOutput` and `P1-ADR-EveryCallIsObserved`, and the
   specification with them. Replay is untouched, since a read changes nothing in the books, but the log no longer
   shows what was asked. A caller whose own port hands the voters out as a list still makes that list: in IBFT's
   use, one allocation a read where `ShowBallot` makes five -- of the 33,060, 26,448 go. With 4 built, what it would
   add is one allocation a read, 6,612, for the two ADRs.
2. **A vote's choice not copied on its way in -- built in 0.8.0 (2026-12-06, the owner's word).**
   `process` copied every vote's choice to hand it to the books, which keep it as the tally's key. Handed by
   reference, the ballot looks the choice up in the tally as it is keyed today and copies it only when the choice is
   new to the ballot. In IBFT's use, where a ballot's votes are for one block, that is a copy a ballot rather than a
   vote processed: measured through IBFT, 8,712 to 1,400, and the run's allocations 145,702 to 138,390. It changes
   no decision and no output: a choice stays opaque bytes, compared byte by byte
   ([P1-ADR-AChoiceIsOpaqueBytes](ADRs/P1-ADR-AChoiceIsOpaqueBytes.md)). The tally keyed so that `&[u8]` finds a
   choice is needed only by a read asked with bytes, as 1's would be.
3. **For the peak** -- untouched by both above, since it is what the books hold, not what a read copies: each open
   ballot keeps its own electorate and thresholds, so a node with many ballots open, as a partitioned one has, holds
   that many copies (IBFT's partition profile: run peak +12.7%). Sharing an electorate between the ballots that hold
   an identical one keeps [P1-ADR-TheElectorateTravelsWithTheBallot](ADRs/P1-ADR-TheElectorateTravelsWithTheBallot.md):
   each ballot is still counted against the electorate it opened with. Since 0.9.0 an open ballot keeps its
   electorate and thresholds as lists, eight bytes a member, where a B-tree held a node of eleven for the first of
   them: 64 bytes for seven members and one threshold, where it held 208. What a partitioned node's ballots hold falls
   with it; sharing would take what is left.
4. **A query for one choice's voters -- built in 0.8.0 (2026-12-06, the owner's word), decided in
   [P1-ADR-OneChoicesVotersAreAQueryOfTheirOwn](ADRs/P1-ADR-OneChoicesVotersAreAQueryOfTheirOwn.md).**
   `ShowVoters { ballot, choice }`, answered `VotersShown { voters }` through `process`, numbered and observed like
   every other call: the specification's 0.7.0, an addition with nothing amended, `ShowBallot` as it was. Both ADRs
   stand, and the log still shows what was asked. In IBFT's use a read makes two allocations, the voters' list and
   the choice the command carries, where `ShowBallot` makes five: of the 33,060, 19,836 go. A form answering the count
   alone would make none, for a caller that needs no names; none asked for it then. IBFT asks now, and it is built
   for 0.10.0 as `CountVoters`, the specification's 0.8.0 (`docs/ALLOCATIONS-PLAN.md`, K4).

Left open, the owner's to decide: 3, which changes no specification. 2 and 4 are built; 1 is set aside while 4
serves.
