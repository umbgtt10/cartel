# Allocations plan -- Cartel's part

**Status:** agreed 2026-12-13, and built the same day on branch `allocations`, slices 0 to 4, released as 0.10.0
(section 7). K5, a closed ballot's books kept for the next opening, built 2026-12-15 on branch
`closed-ballots-reused` as 0.11.0 (section 8), at the owner's word on the EtheRAM allocation measurements of the same
day. The owner answered every question as recommended, and agreed one release for all four tracks:

- **Q11:** (a) one buffer.
- **Q12:** (a) K3 is measured, then built only if the books' tree is at least 10% of Cartel's bytes at IBFT's peak,
  or makes at least 5% of Cartel's allocations; otherwise its figures go to `OPEN_POINTS.md` and the tree stays.
- **Q13:** `CountVoters`, answered `VotersCounted`.

One of four plans written together from the 2026-12-13 collections assessment of the EtheRAM repositories, which
measured what IBFT and Raft allocate, Cartel included. The other three are etheram-core's, etheram-ibft's and
etheram-raft's `docs/COLLECTIONS-PLAN.md`. Cartel stays what it is: it depends on none of them, and nothing here
makes it. Its tracks are K1 to K4. Two are taken up in IBFT's and Raft's plans: IBFT's I6 waits on K4, and Raft's
R6 takes K2.

This extends `OPEN_POINTS.md`'s "Every read copies the ballot out", whose items 2 and 4 are built (0.8.0). Its
item 3, sharing an electorate between ballots, stays the owner's and is not repeated here.

---

## 1. What was measured

DHAT, line by line, over two of the consumers' load profiles, Cartel 0.9.0:

**IBFT, a hundred blocks on seven nodes:** Cartel makes 20,314 of the run's 84,939 allocations (24%), 754 KB.

| line | allocations | what |
|---|---|---|
| `OpenBallot::voters` | 7,700 | `ShowVoters`' answer: the choice's voters cloned, a read |
| `OpenBallot::count` | 4,200 | a choice new to the ballot, its voters' list, and `QuorumReached`'s two lists |
| `OpenBallot::ascending` | 2,800 | opening: the electorate and the thresholds copied, to be sorted and kept |
| `Repeats::all` | 2,800 | opening: the electorate and the thresholds copied again, to find a repeat |

**Raft, a hundred commands a second on five nodes:** 16,569 allocations, nearly all the commit index's watermark.
About 5,520 measures a run, three allocations each:

| line | allocations | what |
|---|---|---|
| `WatermarkRows::answer` | 11,034 | the members collected; the positions collected and sorted |
| `Repeats::all` | 5,521 | the members copied again and sorted, to find a repeat |

At IBFT's peak Cartel's registry holds 15,008 bytes over seven nodes, about 2.1 KB a node: the books' tree of open
ballots and the ballots themselves. How much of it is the tree is K3's first measurement.

---

## 2. K1 -- a ballot opened with one copy of each list, not two

**What.**
- Opening a ballot copies its electorate and its thresholds twice each:
  - `OpeningRows::form` asks `Repeats::lowest` for a repeat, and `Repeats::all` copies and sorts the list;
  - then `OpenBallot::new` copies and sorts it again (`ascending`) to keep it.
- Sorted once, the same copy answers whether a number repeats (two neighbours equal) and is the list the ballot keeps.
- Four allocations an opening become two.

**Where.**
- `crates/core/src/rows/opening_rows.rs`;
- `crates/core/src/rows/repeats.rs`, a form that answers from a sorted list;
- `crates/core/src/registry/books.rs`, `open`;
- `crates/core/src/registry/open_ballot.rs`, a constructor taking lists already sorted.

**What must hold.** Every row in the same order, and the same rejection with the same number:
- the lowest repeated member;
- then the thresholds' rows;
- the lowest threshold out of range;
- the lowest repeated threshold.

A sorted copy finds the lowest repeat as `Repeats::lowest` does. The copies are made only once the electorate is not
empty, as today. No vector changes: released vectors pass unchanged, and no output, rejection or command moves. On
its own it would be a patch; it ships in 0.10.0 with K4 (section 7).

**Tests first:**
- `validation/memory`'s `single_opening` profile records two allocations fewer. Its assertion is updated to the new
  exact figure, not loosened.
- A unit test per row confirms that a repeat is still found at the lowest value.

**In IBFT's use:** 2,800 allocations of a hundred blocks' 84,939.

---

## 3. K2 -- a measure and a claim without their working copies

**What.** `WatermarkRows::answer` allocates three times a measure:
- the members collected;
- `Repeats::lowest`'s sorted copy of them;
- the positions collected and sorted, highest first.

`ClaimRows` is built the same way: a sorted copy of the voters, the counted and the outsiders split, and
`Repeats::all` over the voters. Neither keeps anything; both answer and drop.

**Two ways -- Q11:**

- **(a) One buffer.**
  - The `(member, position)` pairs are copied once and sorted by member: a repeat is two neighbours equal.
  - The same buffer is then partly ordered by position (`select_nth_unstable_by`) for the threshold's place.
  - One allocation a measure, where there are three. A claim's three become one the same way.
- **(b) None.**
  - A repeat found by comparing every pair, and the threshold's place by counting, for each position, how many are at
    least as high.
  - No allocation, and `n²` comparisons: 10 at five members, 496 at thirty-two.
  - Bounded where a bound is given (the electorate's bound), but quadratic where none is.

Recommended: (a). It is linear-logarithmic whatever the size, and it takes two thirds of the cost. (b) is worth
measuring only if the consumers' figures show that last allocation.

**Where.** `crates/core/src/rows/watermark_rows.rs`, `crates/core/src/rows/claim_rows.rs`,
`crates/core/src/rows/repeats.rs`.

**What must hold.** The same rows in the same order, and the same answers. `WatermarkMeasured`'s position is the
threshold-th highest, equal positions included. `ClaimExamined`'s `repeated` stays ascending and each once. Released
vectors pass unchanged. On its own it would be a patch, as K1; it ships in 0.10.0 with K4 (section 7).

**Tests first.** `validation/memory` gains a measure's and a claim's allocation profile, if it has none: written
with today's figures, then seen to fall. The exhaustive matrix and the property tier already pin the answers.

**In Raft's use:** about 11,000 of the 16,569.

---

## 4. K3 -- the books' open ballots in a sorted list

**What.** `Books` keeps its open ballots in a `BTreeMap<Ballot, OpenBallot>`. A node holds a handful of ballots at
once: a few heights' and rounds' phases, more while partitioned, never more than the books' bound when one is given.
That is the size where a sorted list is smaller and faster than a tree (etheram-core's plan, section 1), as
`OpenBallot` already found for its own lists in 0.9.0.

**Measured first.** How much of the 2.1 KB a node at IBFT's peak is the tree's nodes, and how often its leaves are
made and freed as ballots open and close. If it is small, K3 is not worth a breaking release.

**It breaks the crate's public surface.** `rows` is a public module: `OpeningRows::new` and `QueryRows::new` take
`&BTreeMap<Ballot, OpenBallot>`. Changing what the books hold changes their signatures. No vector, output or
behaviour changes, so the specification is untouched. The crate's version is a breaking one (0.10.0).

**Q12.** (a) Measure, then decide. (b) Leave the tree, since the books are not on any consumer's peak. Recommended:
(a), and if it is built, bundle it into the release K4 makes, so the consumers take one breaking version, not two.

**Where.** `crates/core/src/registry/books.rs`, `crates/core/src/rows/opening_rows.rs`,
`crates/core/src/rows/query_rows.rs`, and what reads the books' ballots in order: `ListBallots`, the checkpoint,
closing below a point.

**Measured, 2026-12-13: built.** At the peak of IBFT's hundred blocks on seven nodes, the tree's leaves were 15,008
of Cartel's 17,088 bytes (87.8%), against the 10% that builds it; 14 of its 20,314 allocations, made once and kept.
Each IBFT tally holds one ballot at a time at that peak, where a leaf holds room for eleven. Built as
`OpenBallots`, a list sorted by ballot that grows one place at a time: through IBFT, every profile's peak falls by
13,664 bytes, allocations and reallocations unchanged. A list that doubles saves 9,632; one place at a time is kept.

---

## 5. K4 -- a choice's voters counted, not named

**What.**
- IBFT asks a key's voters on every accepted vote, to know whether they reach its quorum (its I6). It needs their
  names only once they do: to name them in a certificate.
- `ShowVoters` answers the names, and `OpenBallot::voters` clones them: 7,700 allocations of a hundred blocks.
- A command that answers the count alone makes none.
- `OPEN_POINTS.md` foresaw it with item 4: "a form answering the count alone would make none, for a caller that needs
  no names; none asks for it yet". IBFT now asks.

**The addition.** `CountVoters { ballot, choice }`, answered `VotersCounted { count }`:
- through `process`, numbered and observed like every other call, so both P1 ADRs on the entry point and on
  observation stand;
- its rows exactly `ShowVoters`' (`choice-too-long`, `ballot-closed`, `ballot-not-open`, then the count), since it
  is the same question with a smaller answer;
- a choice no member voted for counts zero.

**Q13 -- its name.** `CountVoters` / `VotersCounted`, as recommended, or another the owner prefers: the specification
fixes it for good.

**The slice's routine** (`P1-ADR-EverySliceOnlyAdds`):
1. The specification first: a new section beside §14, the matrix's rows, the schema, the vectors, and `released.json`
   at the release.
2. The specification's model (`crates/spec-model`) answering the new vectors.
3. The crate, test first.
4. Every tier the command touches: unit, conformance, the exhaustive matrix, property, cluster simulation, replay,
   and memory, where a count is profiled at zero allocations.
5. Stages 1 and 2.
6. The specification at 0.8.0, the crate at 0.10.0 (an addition, but a new command a consumer's exhaustive `match`
   must name). Publishing is the owner's call.

**Where.** `spec/`, `crates/spec-model`, `crates/core/src/command.rs`, `output.rs`, `cartel.rs` (one arm),
`registry/books.rs` and `registry/open_ballot.rs` (a count by reference), a new `rows` file if its rows need one,
and every validation tier.

---

## 6. What cannot change

`QuorumReached { count, thresholds, voters }` carries a one-element `thresholds` list and the voters cloned: two
allocations each time a quorum is reached. Released vectors fix that shape, so it stays. `ShowBallot`'s record
stays as it is, for the reason `OPEN_POINTS.md` gives.

---

## 7. Order: one release, 0.10.0

Agreed 2026-12-13: the four tracks ship together as 0.10.0, conforming to the specification's 0.8.0, not as a
patch and then a breaking release.
- **K4 forces 0.10.0 anyway.** It adds a `Command` variant, and IBFT's and Raft's adapters match on `Command`
  without a catch-all, so it breaks their build.
- **A patch would need old signatures kept.** K1 changes `OpenBallot::new` and the opening rows, both public; a patch
  would have to keep constructors nothing uses.
- **Consumers re-record once.** IBFT and Raft take one version and re-record their budgets once.

One branch, a commit a slice, each test seen failing first:

| slice | what | why in this order |
|---|---|---|
| 0 | the memory tier counts allocations, beside the bytes it holds and their peak | K1 and K2 remove copies that never meet the peak; bytes alone cannot see them |
| 1 | K4, the specification first | the largest gain, 7,700 lists in IBFT's run |
| 2 | K1 | -- |
| 3 | K2 | -- |
| 4 | K3, measured, built or left by Q12's rule | it shares `books.rs` with K4 and K1 |
| 5 | the release: changelog, version, `released.json`, the figures through IBFT and Raft | the tag, the push and publishing are the owner's call |

The consumers then take 0.10.0, each on its own branch: IBFT with its I6, Raft as its R6. Nothing here waits on
another repository.

---

## 8. K5 -- a closed ballot's books kept for the next opening (0.11.0, 2026-12-15)

**Measured.** IBFT's hundred blocks on seven nodes at its `main` of 2026-12-15, under a heap profiler: Cartel's
ballots made 14,700 of the run's allocations, 1,400 ballots opened, counted and closed. Four a ballot were Cartel's
own and dropped at its close: the opening's two lists, the first choice's place in the tally and its list of voters.
Two more are the quorum's answer, which section 6 keeps; the rest are IBFT's own commands.

**What.** The books keep a closed ballot's books behind the open ones', and an opening takes the first left: its
electorate and thresholds are refilled in the room those lists have, and a choice new to it takes the place and the
list of voters a closed ballot's choice left. Rows, rejections, outputs and the order they come in are as before; the
specification is untouched, and every vector passes unchanged. An opening refused lets the books it took go, so what
a refused command carried never stays held: the books hold at most as many places as were ever open at once, each
no larger than an opening the bounds admit.

**Measured again,** through IBFT and Raft with the crate patched in:

| | allocations | bytes allocated | run peak |
|---|---|---|---|
| IBFT, hundred blocks | 85,694 to 80,150, -6.47% | -0.71% | +0.22%, 1,056 bytes |
| IBFT, every profile | -2.65% to -6.47% | -0.42% to -0.71% | +0.16% to +0.69% |
| Raft, every profile | 0 to -0.03% | -- | +120 to +160 bytes |

**What it costs.** The peak: a closed ballot's books are held until the next opening takes them, where they were
freed, and each open ballot's books are eight bytes larger for the count of choices that marks the tally's own
places. About 150 bytes a node in IBFT's runs.

**What it leaves.** In IBFT's run, per ballot: the quorum's answer, two lists (section 6), and the opening command's
own two lists -- IBFT copies its electorate and its one threshold into every `OpenBallot` it sends, 2,800 a hundred
blocks. A command owns its lists and is observed whole once answered, so the books cannot take them; only a command
that opens a ballot without carrying them could. That is a specification addition, recorded in `OPEN_POINTS.md`.
