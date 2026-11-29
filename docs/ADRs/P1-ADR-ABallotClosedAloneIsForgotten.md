# P1-ADR-ABallotClosedAloneIsForgotten

- **Status:** Accepted, for the owner's review
- **Date:** 2026-11-29
- **Priority:** P1 (derived)

## Context

One close point fits protocols that decide in order
([P1-ADR-ClosingIsExplicitAndRemembered](P1-ADR-ClosingIsExplicitAndRemembered.md)). Some protocols run several
questions side by side, each in rounds of its own, and settle them out of order:
- HoneyBadger BFT runs N binary agreements an epoch, each advancing its own rounds;
- pipelined Multi-Paxos and EPaxos decide slot 7 while slot 5 is still open.

`CloseBallots { before }` closes every ballot below one question and round, so closing one agreement's old rounds
would also close every lower agreement still running. Left open instead, those rounds' ballots fill the books, and
an `open_ballots` bound sized for the ballots open at once, about 2N for HoneyBadger, refuses the next round's.

Cartel runs on microcontrollers, where every byte the books hold is counted against a budget fixed at construction
([P1-ADR-BoundsGivenAtConstruction](P1-ADR-BoundsGivenAtConstruction.md)).

## Decision

`CloseBallot { ballot }` closes one open ballot alone. Its record is forgotten and nothing of it is kept; it answers
`BallotForgotten`. Below the close point it is refused as closed, and for a ballot not open, as not open. It moves
no close point, and frees the ballot's room under the `open_ballots` bound.

A ballot closed alone is not remembered as closed. Above the close point, a vote in it is refused as not open, and
an opening opens it again, counted afresh. Once a close moves the point past it, it is closed, as every ballot below
the point is.

## Forcing constraints / Evidence

**Remembering costs memory no bound can size.** Keeping each ballot closed alone until the close point passes it
holds an entry for every round every question has run since the last close. A binary agreement's rounds are few in
expectation and unbounded in the worst case. Counted under the `open_ballots` bound, those entries would need it
sized for every round, not for the ballots open at once. Counted under a bound of their own, a full one would
refuse the close and leave the whole record open instead.

**Forgetting is already safe.** A ballot closed alone and opened again is counted afresh, as a restarted instance
counts afresh ([`../DESIGN.md`](../DESIGN.md) §8). A quorum it reaches again is of votes its members cast in it, and
only a member that voted two choices can be counted for both.

**The protocol already knows.** A protocol that closes one question's round knows that question's current round:
that is its own record of what it closed, and it decides what to open.

**It only adds.** A command and an output; no rejection, no checkpoint field; every released vector answers as it
did.

## Rejected alternatives

**A tombstone per ballot closed alone**, until the close point passes it. Rejected: unbounded, or, under the
`open_ballots` bound, a bound sized for every round an epoch runs.

**A close point per question,** closing one question's rounds before a round. Rejected: a map growing with the
questions closed, a field in the checkpoint, and it can close neither one phase without the others nor a question's
last round.

**A field on `CloseBallots`** narrowing it to one question. Rejected: the memory of a close point per question, and
one command answering two shapes.

**Answering `BallotsClosed` with the one ballot.** Rejected: the output would repeat the ballot its command
carried ([P1-ADR-OneEntryPointOneOutput](P1-ADR-OneEntryPointOneOutput.md)).

**Naming the output `BallotClosed`.** Rejected: that is the rejection a ballot below the close point meets, and a
ballot closed alone is not closed in that sense: what meets it next is "not open".

## Consequences

- **Late reads as unknown** for a ballot closed alone, until the close point passes it: the observer sees "not
  open", not "closed". A protocol that closes as it goes moves the point when it can, HoneyBadger at an epoch's end,
  and its late votes are refused as closed from then on.
- **Opening again is the protocol's.** A ballot it means to stay closed it must not open again: Cartel would count
  it afresh.
- **HoneyBadger sizes `open_ballots` at about 2N:** each agreement's current round, a ballot per value, its earlier
  rounds closed alone.

## Enforcement

- The matrix's rows for `CloseBallot`: `ballot-closed`, `ballot-not-open` and `ballot-forgotten`; vectors 110 to
  121.
- The exhaustive matrix: every set of five ballots around a close point, each closed alone, then met by an opening,
  a vote and a query.
- Properties: a ballot closed alone is no longer open and the close point is where it was; every other ballot is as
  it was; a subset of the votes counted, ballots closed alone and opened again among them, reaches no quorum the
  whole set did not.
- The memory tier: questions side by side, their ballots closed one at a time, hold as much after a hundred rounds
  as after one.
- The cluster simulation: nodes that close the ballot alone and open it again keep quorum intersection.

## Related

[P1-ADR-ClosingIsExplicitAndRemembered](P1-ADR-ClosingIsExplicitAndRemembered.md) — the close point, which this
leaves as it is; [P1-ADR-ABallotIsAQuestionARoundAndAPhase](P1-ADR-ABallotIsAQuestionARoundAndAPhase.md) — the
order a close point relies on; [P1-ADR-TheLogIsTheRecord](P1-ADR-TheLogIsTheRecord.md) — why forgetting is safe.
