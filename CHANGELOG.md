# Changelog

The crate's versions. The specification in [`spec/`](spec/SPEC.md) is versioned on its own; each release names the
version it conforms to. The first release is 0.2.0: 0.1.0 on crates.io is the name's placeholder.

## [Unreleased]

## [0.11.0] — 2026-12-15

### Published on crates.io

A closed ballot's books kept for the next opening: an opening refills the lists a closed ballot left, and a choice new
to it takes the place and the list of voters a closed ballot's choice left, so a run that closes its ballots as it
goes allocates nothing to open and count them once its first is done, but the quorum's answer. Conforms to the
specification's version 0.8.0; every vector answered as before, none added. Measured through IBFT, a hundred blocks
on seven nodes: allocations 85,694 to 80,150, every profile's between 2.6% and 6.5% fewer, the bytes allocated 0.4%
to 0.7% fewer -- and every profile's peak between 0.16% and 0.69% higher, 1,056 bytes in a hundred blocks, about 150
a node: the books a closed ballot left are held until the next opening, not freed. Through Raft, whose elections
open few ballots: allocations unchanged within 0.03%, every profile's peak 120 to 160 bytes higher. The minor version
moves for what the changes below call breaking.

#### Changed
- A ballot opened where another was closed takes the books it left: its electorate and thresholds refilled in the
  room those lists have, grown only where the new ones are longer, and the places its tally took kept for its
  choices. An opening there makes no allocation where it made two; a choice new to it none where it made two, its
  place in the tally and its list of voters. An opening refused lets the books it took go, so what a refused command
  carried never stays held, and the books never hold more places than were ever open at once
  (`docs/ALLOCATIONS-PLAN.md`, K5).
- The memory tier: an opening where another was closed holds nothing and makes nothing, where its two tests counted
  64 bytes and two allocations; a vote for a choice new to a ballot opened where a voted one was closed rises by
  nothing, a test of its own.
- **Breaking,** for code that reaches into the books' parts: `OpenBallot::new` is gone. `OpenBallot` is `Default`;
  `refilled(electorate, thresholds)` answers books holding an opening's lists and no choice, and `malformed()` the
  first row those lists break, which the opening rows checked themselves. `OpenBallots::remove` is
  `forget(ballot) -> bool`, the books kept, and `spare()` answers the books an opening fills. `OpeningRows::opened`
  takes the books to open the ballot in. `Ascending` is `Default`, and `refilled(numbers)` refills its list in the
  room it has.

## [0.10.0] — 2026-12-13

### Published on crates.io

What a consumer's run allocates in Cartel: a choice's voters counted without naming them, and the copies an opening,
a measure and a claim made and dropped, gone; the books' open ballots in a list, not a tree. Conforms to the
specification's version 0.8.0; its seven new vectors are released beside the 129 before them, which it answers alike.
Measured through IBFT, a hundred blocks on seven nodes: allocations 79,326 to 76,526, the bytes held at the run's
peak 891,000 to 877,336, every profile's peak 13,664 bytes lower -- and 7,700 allocations more to go once IBFT asks
for a count where it needs no names. Through Raft, a hundred commands a second on five nodes: allocations 246,289 to
235,251, every profile's between 3.5% and 7.7% fewer. The minor version moves for what the changes below call
breaking.

#### Added
- A choice's voters counted (the specification's 0.8.0, §15): `CountVoters { ballot, choice }` answers
  `VotersCounted { count }`, how many voters `ShowVoters` would name, with `ShowVoters`' rows in its order, and
  allocates nothing. Vectors 130 to 136, beside the 129 before them, which it answers alike. For a protocol that needs
  to know whether a choice's voters reach its quorum and names them only once they do (`docs/ALLOCATIONS-PLAN.md`,
  K4).
- The memory tier counts the allocations a measured call makes, beside the bytes it holds and their peak: a copy
  made and dropped between two peaks shows there where it does not in bytes.

#### Changed
- An opening copies its electorate and its thresholds once each, where it copied them twice: the copy sorted to find a
  repeat, two neighbours equal, is the list the ballot keeps. Four allocations an opening become two; every row,
  rejection and number as before (`docs/ALLOCATIONS-PLAN.md`, K1).
- A measure copies its positions once, where it made three lists: sorted by member, a member named twice is two
  neighbours equal, and the same copy is then partly ordered by position as far as the threshold's place. A claim
  copies its electorate once and its voters once, where it made three working copies: the voters' copy gives the
  repeats, then is made each once and kept as the members counted, a member found by a binary search of the
  electorate's copy. A measure's three allocations become one; a claim by members alone, five become two. Every row,
  rejection and answer as before (`docs/ALLOCATIONS-PLAN.md`, K2).
- The books keep their open ballots in a list sorted by ballot, where they kept a tree: one place more as each is
  opened, in the bytes it takes, where the tree's first node held eleven. Measured first, as the plan's Q12 asked: the
  tree was 15,008 of Cartel's 17,088 bytes at the peak of IBFT's hundred blocks on seven nodes, 87.8%, against the
  10% that would build it. Through IBFT, every profile's peak falls by 13,664 bytes, its allocations and
  reallocations unchanged (`docs/ALLOCATIONS-PLAN.md`, K3).
- **Breaking:** `Command` and `Output` gain `CountVoters` and `VotersCounted`; a `match` over either needs their
  arms.
- **Breaking,** for code that reaches into the books' parts: `registry::open_ballots::OpenBallots` holds the open
  ballots, and `OpeningRows::new` and `QueryRows::new` take it where they took `&BTreeMap<Ballot, OpenBallot>`.
  `rows::repeats::Repeats` is `rows::ascending::Ascending`, a list copied once in ascending order, and `OpenBallot`
  keeps its electorate and thresholds as two of them; `OpenBallot::new` takes them so. `OpeningRows::opened` answers
  the ballot to open or the row that refuses it, where `refusal` answered the row alone.

## [0.9.0] — 2026-12-06

### Published on crates.io

The books' space, for the boards: Cartel's code and what an open ballot holds. Nothing a receipt says changes.
Conforms to the specification's version 0.7.1; its one new vector is released beside the 128 before them, which it
answers alike. Measured through IBFT, a hundred blocks on seven nodes: allocations 118,554 to 99,030 (-16.5%), the
bytes held at the run's peak 754,280 to 747,632. The minor version moves for what the changes below call breaking.

#### Changed
- **Breaking:** a `Choice` holds up to 32 bytes, a hash's length, in place, and a longer one whole apart:
  `Choice::new(&[u8])` makes one and `Choice::bytes()` reads it, where `bytes` was a public field. Equality and order
  are the bytes' as before. A choice of a hash's length is made without the heap -- IBFT made one for every vote and
  every read.
- An open ballot keeps its electorate, its thresholds and its tally as lists in ascending order, each choice's voters
  sized once for the electorate, where B-trees held a node of eleven for the first entry of each: a ballot of seven
  members and one threshold holds 64 bytes where it held 208, and a vote for a choice new to it 144 where it held
  1,088. A claim's distinct voters and the repeats are found by sorting, not by a set. No `BTreeSet` is left in the
  crate, nor the stable sort collecting into one brought.
- **Breaking:** `OpenBallot::new` takes the electorate and the thresholds as slices, in any order, and
  `Repeats::all` answers a list, ascending.
- Measured for the boards' target (`thumbv7em-none-eabihf`), the crate built as a dependency: 64,627 bytes to 47,193
  at the release profile's defaults (-27.0%), 43,871 to 35,392 at opt-level "s"; its B-tree code 30,032 to 14,714,
  and no stable sort.
- The implementation plan retired at the owner's word, every slice built: its additivity rules and each slice's
  routine are `P1-ADR-EverySliceOnlyAdds`; what waits until a protocol asks is the README's roadmap; the rest of
  IBFT's integration is IBFT's parity plan's part 4; the plan is in `docs/history/`. The README's roadmap names one
  choice's voters, 0.8.0's.

#### Added
- The specification's 0.7.1: vector 129, a choice of forty bytes counted, reaching the quorum, named in an
  equivocation and shown as any other, beside the thirty-two bytes that start it and one that goes on past it. No
  vector carried a choice longer than a hash, and those are the choices the crate now holds apart.
- `Choice`'s tests; the memory tier's one opening alone, and a vote for a new choice measured to the byte.

## [0.8.0] — 2026-12-06

### Published on crates.io

Two answers to the open point "Every read copies the ballot out": a vote's choice is no longer copied on its way into
the books, and one choice's voters are a query of their own, `ShowVoters`. Conforms to the specification's version
0.7.0; its 7 new vectors are released beside the 121 before them, which it answers alike. Measured through IBFT, a
hundred blocks on seven nodes, the two together take the run's allocations from 145,702 to 118,554 (-18.6%).

#### Changed
- `process` hands a vote's choice to the books by reference, and a ballot copies it into its tally only when it
  counts that choice for the first time; a vote for a choice the ballot already counts finds it there. Measured
  through IBFT, a hundred blocks on seven nodes: 8,712 copies of a choice to 1,400, one a ballot, and the run's
  allocations 145,702 to 138,390 (-5.0%).
- **Breaking, for a caller of the books themselves:** `Books::cast` and `OpenBallot::count`, in the public
  `registry` module, take the choice as `&Choice`. A caller of `Cartel::process` is untouched.

#### Added
- One choice's voters (the specification's 0.7.0, §14): `ShowVoters { ballot, choice }` answers
  `VotersShown { voters }`, that choice's voters in ascending order and nothing else of the ballot -- none for a
  choice no member voted for. A query as `ShowBallot` is, numbered and observed, changing nothing. A choice longer
  than the `choice` bound is refused first, as a vote carrying it is; then a ballot below the close point as closed,
  and one not open as not open. `Command` and `Output` gain the variants, so a caller matching every one of them,
  as IBFT's adapter does, names the new ones; no rejection, origin or checkpoint field is added.
  `P1-ADR-OneChoicesVotersAreAQueryOfTheirOwn` and DESIGN.md §11 record the decision. Measured through IBFT, a read
  makes two allocations where `ShowBallot`'s record made five: the run's allocations 138,390 to 118,554 (-14.3%).
- The ladder: 7 vectors; a matrix tier asking a ballot open over three members, and one not open, for choices of
  none to three bytes after every way the members may have voted two choices, under every choice bound up to two,
  open or closed; `ShowVoters` in the random sequences, and so in the properties and replay.
- The memory tier: one vote measured alone -- a vote for a choice its ballot already counts holds nothing more at
  any moment, and a vote for a choice new to its ballot rises by what the books keep of it; one read measured alone
  -- one choice's voters make their list and nothing else, and nothing for a choice no member voted for; the busy
  run's queries include `ShowVoters`, holding nothing.

## [0.7.0] — 2026-11-29

### Published on crates.io

Closing one ballot at a time, the first of the items the plan keeps for later to be built, for HoneyBadger BFT's
binary agreements, which decide out of order. Conforms to the specification's version 0.6.0; its 12 new vectors are
released beside the 109 before them, which it answers alike.

#### Changed
- The README: the commands table, the status and the counts follow; the integrator notes for HoneyBadger BFT say
  that closing one ballot at a time exists from 0.7.0, and how an agreement's rounds are let go of.

#### Added
- Closing one ballot at a time (the specification's 0.6.0), for a protocol that decides out of order:
  `CloseBallot { ballot }` closes one open ballot alone and answers `BallotForgotten`. Below the close point it is
  refused with `BallotClosed`, and a ballot not open with `BallotNotOpen`. Nothing of the ballot is kept: the close
  point does not move and its room under the `open_ballots` bound is free again; above the point a vote for it is
  refused as not open, and an opening counts it afresh. `Command` and `Output` gain the variants; no rejection,
  origin or checkpoint field is added.
- The ladder: 12 vectors; a matrix tier closing each of five ballots alone around a close point, then meeting each
  with an opening, a vote, a query and a close; properties that a ballot closed alone is no longer open and the
  close point where it was, and that a subset of the votes counted, ballots closed alone and opened again among
  them, reaches no quorum the whole set did not; closes of one ballot in the random sequences and so in replay; a
  memory run of questions side by side, their ballots closed one at a time, holding as much after a hundred rounds
  as after one; a cluster simulation whose nodes close the ballot alone and open it again, quorum intersection kept
  and the ballot counted afresh. A close that forgets every phase of its round, one that keeps the record, and one
  answering from state the log does not hold, each planted in the crate, are caught by conformance, the matrix,
  the properties, the memory tier, the cluster simulation and replay.
- DESIGN.md §10 settles the design for the owner's review, with `P1-ADR-ABallotClosedAloneIsForgotten`: a ballot
  closed alone is forgotten, since remembering it would cost memory no bound can size.

## [0.6.2] — 2026-11-29

### Published on crates.io

A patch release: the README and the crate's front page only; nothing the crate does changes. Conforms to the
specification's version 0.5.0.

#### Changed
- The status names one version, the one on crates.io, beside the slices' build date.
- The roadmap names Raft as the protocol whose integration is built.
- "No untested paths exist" gives way to what the gates measure: the vectors exercise every row of the decision
  table, and every line, region and function of the library is covered, by every tier and by the vectors alone.
- Integrator notes for HoneyBadger BFT: one ballot per value, so an honest node relaying both values is never
  reported as an equivocation, and the `open_ballots` bound sized for about 2N ballots.
- The siblings section is the one the four bookkeepers share: the protocol in the middle, a call each makes, and
  which of them Raft runs on. The front page says the same.
- The project status counts 232 tests, the sum of the validation table's: the 121 the xtask held went to serge4rust
  with its gates.

## [0.6.1] — 2026-11-16

### Published on crates.io

A patch release: nothing the crate does changes. Conforms to the specification's version 0.5.0.

#### Changed
- Edition 2024, as the three bookkeepers now are; `rust-version` stays 1.85. rustfmt's 2024 style reflows the
  source. A crate's edition is its own, so no caller is touched.

## [0.6.0] — 2026-11-16

### Published on crates.io

Slice 5, claims, the last slice the plan holds. Conforms to the specification's version 0.5.0; its 17 new vectors
are released beside the 92 before them, which it answers alike.

#### Changed
- `Cartel::new` and `Cartel::process` are `#[must_use]`, as faction's are.
- The README and the crate's front page follow the outline the three bookkeepers now share; both pages' examples
  run as doctests. The agent rules are the set the three now share, and the ADR index carries the table of the
  principles they hold in common.

#### Added
- Claims (slice 5, the specification's 0.5.0): `ExamineClaim` takes an electorate, a threshold and the voters
  presented as a quorum, and answers `ClaimExamined` with facts -- the members counted, the outsiders, the voters
  named more than once, each once in ascending order, and whether the members counted reach the threshold. A
  repeated voter counts once and an outsider not at all; whether either rejects the claim is the protocol's. An
  empty electorate, one naming a member twice, or a threshold out of range is refused by the rows an opening meets.
  Examining names no ballot, changes nothing and keeps nothing, so no bound applies to it. `Repeats` gains `all`.
- The ladder: 17 vectors; a matrix tier over every electorate of up to three members, every threshold 0 to 4 and
  every list of up to three voters from four; properties that a claim changes nothing and that fewer voters reach no
  threshold the whole list did not; claims in the random sequences. A repeat counted twice, outsiders counted, and
  repeats left unlisted, each planted in the crate, are caught by conformance, the matrix and two properties.

## [0.5.0] — 2026-11-16

### Published on crates.io

Slice 4, the bounds. Conforms to the specification's version 0.4.0; its 18 new vectors are released beside the 74
before them, which it answers alike.

#### Added
- The bounds (slice 4, the specification's 0.4.0): `Fresh` carries `Bounds` -- the most ballots open at once, the
  most members an electorate may name, the most bytes a choice may have -- each optional, and `Bounds::default()`
  binds nothing. A command that would exceed one is refused, naming the bound: `ElectorateTooLarge` after the
  opening's form is checked, `BooksFull` last, only for an opening that would add a ballot, and `ChoiceTooLong`
  before anything else a vote meets. The checkpoint carries the bounds.
- The ladder: 18 vectors; the opening and vote matrices swept again under every bound up to two, none included;
  properties that the crate answers as the model under any bounds and that the books never exceed one; replay
  under any bounds; a memory run filled to the bounds and flooded beyond them, holding after a thousand rounds
  exactly what it held full. Each of three bounds planted broken is caught by conformance, the matrix and two
  properties, and the books bound also by the memory tier.

#### Changed
- `Fresh` and `Checkpoint` gain a `bounds` field; a caller building a `Fresh` adds `bounds: Bounds::default()` to keep
  today's behaviour. The books and an open ballot's record move to `registry/`; no type a caller builds moved.

## [0.4.0] — 2026-11-16

### Published on crates.io

Slice 3, the watermark. Conforms to the specification's version 0.3.0; its 14 new vectors are released beside the 60
before them, which it answers alike.

#### Added
- The watermark (slice 3, the specification's 0.3.0): `MeasureWatermark` takes each member's position and a threshold
  and answers `WatermarkMeasured`, the highest position at least that many members have reached. It keeps no
  position and touches no ballot. A member named twice, or a threshold of 0 or above the members given, is refused
  by the same rows an opening meets: `RepeatedMember` and `ThresholdOutOfRange`.
- The ladder: 14 vectors; a matrix tier for the measure; properties that a higher threshold never raises the
  watermark and a member further on never lowers it. A reversed sort planted in the measure is caught by four tests.

## [0.3.0] — 2026-11-16

### Published on crates.io

Slice 2, closing. Conforms to the specification's version 0.2.0; its 18 new vectors are released beside the 42 of
0.1.0, which it answers alike.

#### Added
- Closing (slice 2, the specification's 0.2.0): `CloseBallots` closes every ballot before a question and a round and
  names them; the books remember the close point, which only moves forward. A close at or behind it is refused with
  `CloseBehind`, naming it; an opening, a vote or a query for a ballot below it is refused with `BallotClosed`. The
  checkpoint holds the close point once a close has moved it, and nothing for it before, so every released vector
  answers alike.
- The ladder: 18 vectors, a matrix tier for closing, and the property tier's new invariants -- a close leaves every
  ballot at or above its point as it was, and no open ballot is ever below the close point. The memory tier: books
  closed as they go hold as much after a hundred ballots as after one.

#### Changed
- The rows are grouped under `rows/`: `cartel::rows::opening_rows`, `cartel::rows::query_rows` and the new
  `cartel::rows::closing_rows`. `src/` would otherwise hold more files than the house allows. `Checkpoint` gains
  `close_point`; `Command`, `Output` and `Rejection` gain the closing variants.

## [0.2.0] — 2026-11-16

### Published on crates.io

Slice 1, ballots. Conforms to the specification's version 0.1.0. The first version of the crate on
[crates.io](https://crates.io/crates/cartel/0.2.0); 0.1.0 there is the name's placeholder.

#### Added
- The workspace, laid out by role: the crate in `crates/core/`, the specification's model in `crates/spec-model/`,
  the packages that check them in `validation/`, the gates in `xtask/`, ported from beggar's.
- The specification, version 0.1.0, ballots: the prose, the schema, a decision table of 16 rows and 42 conformance
  vectors, every expected receipt written by hand. `released.json` lists the released vectors, none yet.
- The specification's independent model, `cartel-spec-model`, never published: every vector answered as written on
  the first run, each deciding by exactly the rows it names.
- The crate's first slice, ballots: `Cartel::new` from a fresh origin and an observer, and `process`, one entry point
  answering `OpenBallot`, `CastVote`, `ShowBallot`, `ListBallots` and `ShowBooks` on numbered receipts. Every vector
  answered and every call reported as answered. `NoOpObserver` for a caller with no use for one.
- The rest of the testing ladder: the exhaustive matrix over small electorates, every threshold and two choices; the
  property tier, crate against model, receipts numbered, ballots not interfering, no member counted twice, and any
  subset of the votes counted reaching no quorum the whole set did not; the replay tier, logs rebuilt and a lost line
  found; the cluster simulation, quorum intersection kept with equivocating members, lost, duplicated and reordered
  votes and fresh restarts; the memory tier, refusals and queries holding nothing and nothing left after a drop.
