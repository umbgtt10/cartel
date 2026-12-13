# P1-ADR-OneChoicesVotersAreAQueryOfTheirOwn

- **Status:** Accepted, the owner's word of 2026-12-06; amended 2026-12-13, the owner's word: their count, a query
  of its own too
- **Date:** 2026-12-06
- **Priority:** P1 (derived)

## Context

A query is a command like any other: numbered, reported to the observer, answered with an output the log keeps
([P1-ADR-OneEntryPointOneOutput](P1-ADR-OneEntryPointOneOutput.md),
[P1-ADR-EveryCallIsObserved](P1-ADR-EveryCallIsObserved.md)). An output owns what it says, so a query's answer is
built afresh every time it is asked.

Until 0.8.0 the only query naming a ballot was `ShowBallot`, answered with the ballot's whole record: the
electorate, the thresholds, and every choice with its bytes and its voters. A protocol that needs one choice's
voters -- whether they reach its quorum, or who they are, to name them in a certificate -- paid for the whole record.
IBFT asks after every vote it counts: measured through it, a hundred blocks on seven nodes, `ShowBallot`'s record
was 33,060 of the 57,186 allocations Cartel made, five a read (the open point "Every read copies the ballot out",
2026-12-04).

## Decision

`ShowVoters { ballot, choice }` answers one choice's voters, `VotersShown { voters }`, in ascending order, and
nothing else of the ballot: none for a choice no member voted for. It is a query as `ShowBallot` is, numbered and
observed, changing nothing but the receipt number. Its rows, in order: a choice longer than the `choice` bound
refused as `CastVote` refuses it, before the books are read; a ballot below the close point refused as closed; a
ballot not open refused as not open; otherwise the voters. The specification's 0.7.0; `ShowBallot` stays as it is.

## Forcing constraints / Evidence

**The two ADRs stand.** A read outside `process` would cost less, but it would be a call neither numbered nor
observed: the log would no longer show what was asked. A narrower query keeps every call in the log and costs the
list it answers.

**What it saves, measured through IBFT.** A read makes two allocations, the voters' list and the choice the command
carries, where `ShowBallot` made five: 19,836 of the 33,060. A borrowing read would make one, the list IBFT's own
port hands out: 6,612 more, for the two ADRs.

**It only adds.** A command and an output, three existing rows serving it and one of its own; no rejection, no
checkpoint field; every released vector answers as it did.

## Rejected alternatives

**A read that borrows the books,** one choice's voters by reference outside `process`. Rejected while a narrower
query serves: it amends `P1-ADR-OneEntryPointOneOutput` and `P1-ADR-EveryCallIsObserved`, for one allocation a read.

**The count alone,** answering how many voters and no names. Not built in 0.8.0, when IBFT named the voters in its
certificates and asked for nothing less; built in 0.10.0 once it did (see the amendment below).

**Answering a choice too long with no voters.** True, since no such choice is ever counted, but the command's own
size is checked first for every command that carries one; a vote carrying it is refused, and so is a read.

**Answering whether a threshold is reached.** Rejected: a threshold is reached by a vote, once, and the vote's
receipt says so (`QuorumReached`). The count is the number of voters shown.

## Consequences

- **A protocol reads what it needs.** `ShowBallot` remains for the whole record, a replay's or an operator's.
- **The log shows the question.** Each read is a line, its choice beside its answer.

## Enforcement

- The matrix's rows for `ShowVoters`: `choice-too-long`, `ballot-closed`, `ballot-not-open` and `voters-shown`;
  vectors 122 to 128.
- The exhaustive matrix: a ballot open over three members and one not open, every way the members may have voted
  two choices, every choice bound up to two, open or closed, asked for choices of none to three bytes.
- The random sequences, and so the properties and replay, carry `ShowVoters`.
- The memory tier: a read of one choice's voters holds their list and nothing else, and none for a choice no member
  voted for; the busy run's queries, `ShowVoters` among them, hold nothing.

## Amendment, 2026-12-13: the count

IBFT asks for a key's voters on every vote it accepts, to know whether they reach its quorum yet, and needs their
names only once they do. `CountVoters { ballot, choice }` answers `VotersCounted { count }`: how many voters
`ShowVoters` would name, zero for a choice no member voted for. It is a query as `ShowVoters` is -- numbered,
observed, changing nothing but the receipt number -- with the same rows in the same order: `choice-too-long`,
`ballot-closed`, `ballot-not-open`, then its own, `voters-counted`. The specification's 0.8.0; it allocates nothing.
The two ADRs this one keeps stand, and the log still shows the question.

**Enforcement:** the matrix's rows, three serving it and `voters-counted`; vectors 130 to 136, one of them asking
both queries of the same books side by side; the exhaustive matrix asks it as it asks `ShowVoters`; the random
sequences carry it; the memory tier holds a count of three voters to nothing at all.

## Related

[P1-ADR-OneEntryPointOneOutput](P1-ADR-OneEntryPointOneOutput.md) and
[P1-ADR-EveryCallIsObserved](P1-ADR-EveryCallIsObserved.md) — which this keeps;
[P1-ADR-AChoiceIsOpaqueBytes](P1-ADR-AChoiceIsOpaqueBytes.md) — how the choice asked for is matched;
[P1-ADR-NoEvidenceInTheBooks](P1-ADR-NoEvidenceInTheBooks.md) — why the voters, and not their signatures.
