# cartel — the specification

**Version 0.8.0.** The four parts of this specification are versioned together: this prose, the data model in
[`schema.json`](schema.json), the decision table in [`matrix.json`](matrix.json) and the conformance vectors in
[`vectors/`](vectors/). It is normative; the `cartel` crate is one implementation of it, and where the two disagree
the specification is right ([`P0-ADR-SpecificationIsNormativeCrateIsReference`](../docs/ADRs/P0-ADR-SpecificationIsNormativeCrateIsReference.md)).

**What 0.8.0 covers:** ballots, closing, the watermark, the bounds, claims, closing one ballot at a time, one
choice's voters and their count. An instance, created fresh with the bounds it is given, and the observer it reports
every call to; `OpenBallot`, `CastVote`, `CloseBallots` and `CloseBallot`; `MeasureWatermark` and `ExamineClaim`; the
queries `ShowBallot`, `ShowVoters`, `CountVoters`, `ListBallots` and `ShowBooks`, the checkpoint; each with every row
it has. 0.7.0 is 0.6.0 with one choice's voters (§14); 0.7.1 is 0.7.0 with one vector more, a choice longer than a
hash counted as any other; 0.8.0 is 0.7.1 with one choice's voters counted (§15). No version changed what an earlier
one answers. What later versions may add is §16.

## 1. Conventions

**Every u64 is a string of decimal digits**, with no sign, no leading zero and no exponent, its value within
`0..=18446744073709551615`. Many JSON parsers read numbers as 64-bit floats, exact only to 2⁵³.

**Every value of an enumeration is an object with exactly one member**, named for the value: `{"ListBallots": {}}`,
`{"CommandRejected": {"RepeatedMember": {"member": "3"}}}`. A value that carries nothing carries the empty object.

**Names are the vocabulary's** ([`DESIGN.md`](../docs/DESIGN.md) §4). Commands are imperative and outputs past
participle, so what a caller asked for and what happened cannot be confused.

**A choice is a sequence of bytes, possibly empty**, written as a string of lowercase hexadecimal digits, two to a
byte: the empty choice is `""`, the bytes `0x0a 0xff` are `"0aff"`. Choices are compared byte by byte, and ordered
lexicographically: the first byte that differs decides, and a choice that is the start of another comes before
it. Their written forms order the same way.

**Canonical order.** Wherever an answer lists them:
- ballots come in ascending order of question, then round, then phase;
- members, voters and thresholds come in ascending order;
- a tally's choices come in the choices' order.

An answer has exactly one form, so two implementations' logs of the same calls are identical.

**Growth.** A member a later version adds to a form is omitted wherever it holds the value that keeps the earlier
version's behaviour. Every answer this version gives is therefore given the same, character for character, by
every later version, and every vector released here passes unchanged there
([`P1-ADR-TheQuorumShapeIsLeftOpen`](../docs/ADRs/P1-ADR-TheQuorumShapeIsLeftOpen.md)).

## 2. An instance

**An instance is created fresh**, with an instance id, the bounds it is given, and an observer (§3). The instance id is a node and an
incarnation; it tells one instance's receipts from another's. The caller guarantees that an incarnation never
repeats for its node: a node that restarts is a new instance
([`P1-ADR-TheLogIsTheRecord`](../docs/ADRs/P1-ADR-TheLogIsTheRecord.md)).

**A fresh instance holds no ballot**, and its first receipt is number 1.

**The bounds** are three numbers, each given when the instance is created or left out
([`P1-ADR-BoundsGivenAtConstruction`](../docs/ADRs/P1-ADR-BoundsGivenAtConstruction.md)):
- `open_ballots`: the most ballots open at once;
- `electorate`: the most members a ballot's electorate may name;
- `choice`: the most bytes a counted choice may have.

A bound left out is no bound, and an instance given none answers every command as 0.3.0 does. A bound of 0 is a
bound like any other: under an `open_ballots` or an `electorate` of 0 no ballot opens, and under a `choice` of 0 only
the empty choice is counted. No command changes a bound.

**The books never exceed a bound given.** A command that would is refused and changes nothing (§5, §6), so the
books hold at most `open_ballots` ballots, each with at most `electorate` members and as many choices, each of at
most `choice` bytes. The bounds protect memory, not progress: a full instance refuses an honest ballot as readily
as a faulty one, and which ballots to open, and what to do when an opening is refused, is the protocol's.

## 3. One entry point, one output

**Every call is a command, and every command is answered with a receipt**: an output and a number. The number is
one more than the instance's previous receipt's, the first being 1, whatever the output. A refused command and a
query are numbered like the rest ([`P1-ADR-OneEntryPointOneOutput`](../docs/ADRs/P1-ADR-OneEntryPointOneOutput.md)).

**The answer is total and deterministic.** Every command has exactly one output in every state, given by the first
row of [`matrix.json`](matrix.json) that applies, in the matrix's order. The same state and the same command give
the same receipt.

**Every call is reported to the instance's observer**, given when the instance is created. It is told the command
and its receipt, exactly once, by the time the receipt is returned, a refused command and a query like the rest.
The observer is told and answers nothing, so it cannot change an output. An instance with no use for one is given
an observer that does nothing ([`P1-ADR-EveryCallIsObserved`](../docs/ADRs/P1-ADR-EveryCallIsObserved.md)).

**A refusal changes nothing** but the receipt number. Every refusal is `CommandRejected`, carrying a rejection that
says why, and what the log needs beside the command. **A query changes nothing** but the receipt number either.

**An output says what happened, never what was asked.** The command is beside it in the log, so an output does not
repeat the ballot, the member or the choice the command carried.

## 4. Ballots and the books

**A ballot is a question, a round and a phase**, three u64. Cartel never interprets them: the question is what is
being decided, the round one attempt at deciding it, the phase a stage of a round, each named by the protocol that
drives the instance ([`P1-ADR-ABallotIsAQuestionARoundAndAPhase`](../docs/ADRs/P1-ADR-ABallotIsAQuestionARoundAndAPhase.md)).

**The books are the open ballots and the close point.** Each open ballot has its record:
- **the ballot;**
- **its electorate:** the members who may vote in it, distinct, in ascending order;
- **its thresholds:** distinct numbers, each from 1 to the electorate's size, in ascending order;
- **its tally:** for each choice voted in it, its voters, in ascending order. A choice no one voted for is not in
  the tally.

A ballot is open from the `OpenBallot` that opens it until a `CloseBallots` closes it (§10), or a `CloseBallot`
closes it alone (§13).

**The close point** is none on a fresh instance, and a question and a round once a close has moved it. Points are
ordered by question, then round. A ballot is **below** the close point when its question and round come before the
point's, whatever its phase; a ballot whose question and round are the point's is not below it. A ballot below the
close point is **closed**: it is not open, and cannot be opened again, and the rows that meet it say it is closed,
not that it is unknown ([`P1-ADR-ClosingIsExplicitAndRemembered`](../docs/ADRs/P1-ADR-ClosingIsExplicitAndRemembered.md)).

**A member is a voter of at most one choice in a ballot.** A choice's **count** is how many voters it has. A
threshold is **reached** for a choice by the vote that makes the choice's count equal to it: once, and only by
that vote. A vote raises its choice's count by exactly one and a ballot's thresholds are distinct, so a vote
reaches at most one threshold.

**Ballots do not interfere.** A command that names a ballot changes no other ballot's record, and what it answers
depends on no other ballot's record. A member may vote one choice in one ballot and another in the next. A close
names a point, not a ballot: it closes every ballot below the point and leaves the rest as they were. A close of one
ballot closes that ballot alone.

**Forgetting is safe.** Given any subset of the votes counted in a ballot, the rules reach no threshold for a choice
that the whole set did not reach for it. A crash can make an instance miss a quorum, and never report one the votes
it had counted did not reach. One case is the protocol's to weigh: a member that voted two choices, a faulty one,
may have its second counted by an instance that forgot its first. Quorum intersection, which the protocol's choice
of thresholds gives, keeps that from deciding two choices ([`DESIGN.md`](../docs/DESIGN.md) §8).

## 5. `OpenBallot`

**Carries:** `ballot`; `electorate`, a list of members; `thresholds`, a list of numbers. The order of either list
does not matter. The electorate and the thresholds are the protocol's, handed in with the ballot and counted against
for as long as it is open ([`P1-ADR-TheElectorateTravelsWithTheBallot`](../docs/ADRs/P1-ADR-TheElectorateTravelsWithTheBallot.md),
[`P1-ADR-TheProtocolSuppliesTheThresholds`](../docs/ADRs/P1-ADR-TheProtocolSuppliesTheThresholds.md)).

**Checked in this order:**

| row | situation | output |
|---|---|---|
| `empty-electorate` | `electorate` is empty | `CommandRejected(EmptyElectorate)` |
| `repeated-member` | `electorate` names a member more than once | `CommandRejected(RepeatedMember { member })`, the lowest such member |
| `no-thresholds` | `thresholds` is empty | `CommandRejected(NoThresholds)` |
| `threshold-out-of-range` | a threshold is 0, or above the number of members in `electorate` | `CommandRejected(ThresholdOutOfRange { threshold })`, the lowest such threshold |
| `repeated-threshold` | a threshold is given more than once | `CommandRejected(RepeatedThreshold { threshold })`, the lowest such threshold |
| `electorate-too-large` | an `electorate` bound is given, and `electorate` names more members than it | `CommandRejected(ElectorateTooLarge { bound })`, the bound |
| `ballot-closed` | `ballot` is below the close point | `CommandRejected(BallotClosed)` |
| `ballot-already-open` | `ballot` is open | `CommandRejected(BallotAlreadyOpen)` |
| `books-full` | an `open_ballots` bound is given, and the open ballots number it | `CommandRejected(BooksFull { bound })`, the bound |
| `ballot-opened` | otherwise | `BallotOpened` |

**Opened:** the ballot is open, with its electorate and its thresholds as given, each in ascending order, and an
empty tally.

**Each bound is checked where it bears.** An electorate's size is the command's own, checked with the rest of what
the command carries, before the books are read. The bound on open ballots bears only on an opening that would add a
ballot: one below the close point or already open adds none, and is refused for that. So it is checked last, and a
full instance opens again as soon as a close frees a ballot (§10).

## 6. `CastVote`

**Carries:** `ballot`; `member`, the voter; `choice`, what it votes for. A vote is cast only after the protocol has
verified it: Cartel checks no signature and keeps no evidence
([`P1-ADR-NoEvidenceInTheBooks`](../docs/ADRs/P1-ADR-NoEvidenceInTheBooks.md)).

**Checked in this order:**

| row | situation | output |
|---|---|---|
| `choice-too-long` | a `choice` bound is given, and `choice` has more bytes than it | `CommandRejected(ChoiceTooLong { bound })`, the bound |
| `ballot-closed` | `ballot` is below the close point | `CommandRejected(BallotClosed)` |
| `ballot-not-open` | `ballot` is not open | `CommandRejected(BallotNotOpen)` |
| `not-a-member` | `member` is not in the ballot's electorate | `CommandRejected(NotAMember)` |
| `already-counted` | `member` is a voter of `choice` in the ballot | `CommandRejected(AlreadyCounted)` |
| `equivocation` | `member` is a voter of another choice in the ballot | `CommandRejected(Equivocation { counted })`, the choice it is a voter of |
| `quorum-reached` | otherwise, and the vote reaches a threshold of the ballot | `QuorumReached { count, thresholds, voters }` |
| `vote-counted` | otherwise | `VoteCounted { count }` |

**Counted**, in the last two rows: `member` becomes a voter of `choice` in the ballot.
- `count` is the choice's count with the vote.
- `thresholds` lists the thresholds the vote reached: in 0.1.0 exactly one, the count itself. It is a list so that
  forms of the quorum a later version may add, where one vote can reach several, answer in the same form.
- `voters` are the choice's voters with the vote, in ascending order: the quorum.

**An equivocation is reported, not judged.** The vote counted stays counted, the vote offered is not counted, and
nothing else follows: what to do with a member that voted two choices is the protocol's
([`P1-ADR-EquivocationIsReportedNotJudged`](../docs/ADRs/P1-ADR-EquivocationIsReportedNotJudged.md)). The choice
offered is the command's, beside the output in the log.

**A choice too long is refused before the books are read**, as the command's own size: whatever the ballot and the
member, a vote carrying it is never counted.

## 7. `ShowBallot`

**Carries:** `ballot`. **Changes nothing** but the receipt number.

| row | situation | output |
|---|---|---|
| `ballot-closed` | `ballot` is below the close point | `CommandRejected(BallotClosed)` |
| `ballot-not-open` | `ballot` is not open | `CommandRejected(BallotNotOpen)` |
| `ballot-shown` | otherwise | `BallotShown { record }`, the ballot's record |

## 8. `ListBallots`

**Carries nothing. Changes nothing** but the receipt number.

| row | situation | output |
|---|---|---|
| `ballots-listed` | always | `BallotsListed { ballots }`, the open ballots, in canonical order |

## 9. `ShowBooks`, the checkpoint

**Carries nothing. Changes nothing** but the receipt number.

| row | situation | output |
|---|---|---|
| `books-shown` | always | `BooksShown { checkpoint }` |

**The checkpoint** is the instance id, the bounds given, the close point when there is one, every open ballot's
record in canonical order, and the next receipt's number. It has no member for a bound left out, nor for the bounds
when none is given, nor for the close point while there is none (§1). It describes the state after its own call:
its next receipt number is one more than the number of the receipt that carries it.

## 10. `CloseBallots`

**Carries:** `before`, a point: a question and a round. When to let go is the protocol's: when a round or a
question is done, it closes what lies before it
([`P1-ADR-ClosingIsExplicitAndRemembered`](../docs/ADRs/P1-ADR-ClosingIsExplicitAndRemembered.md)).

| row | situation | output |
|---|---|---|
| `close-behind` | there is a close point, and `before` is at it or before it | `CommandRejected(CloseBehind { close_point })`, the close point |
| `ballots-closed` | otherwise | `BallotsClosed { ballots }`, the ballots it closed, in canonical order |

**Closed:** the close point becomes `before`, and every open ballot below it is closed and forgotten, its record
gone. Ballots at or above the point are left as they were. A close that closes no ballot still moves the point. The
ballots it closes no longer count toward the bound on open ballots (§2).

**The point only moves forward.** A close at or behind it is refused and changes nothing; the refusal says where
the point stands, so a protocol that closes backwards -- a bug, or a replay after a restart -- shows in the log.

## 11. `MeasureWatermark`

**Carries:** `positions`, each a member and the position it has reached; `threshold`. The positions are the
protocol's own, given each time: how far each member's log is matched, or which round of its messages each member
has acknowledged. Cartel keeps none of them, and the order they are given in does not matter
([`P1-ADR-TheWatermarkIsMeasuredNotKept`](../docs/ADRs/P1-ADR-TheWatermarkIsMeasuredNotKept.md)).

| row | situation | output |
|---|---|---|
| `repeated-member` | `positions` name a member more than once | `CommandRejected(RepeatedMember { member })`, the lowest such member |
| `threshold-out-of-range` | `threshold` is 0, or above the number of members in `positions` | `CommandRejected(ThresholdOutOfRange { threshold })` |
| `watermark-measured` | otherwise | `WatermarkMeasured { position }`, the watermark |

**The watermark** is the highest position at least `threshold` of the members have reached: a position a member has
reached when its own is that position or beyond. Every member reaches 0, so the watermark of any threshold in range
is a position some member gave.

**Changes nothing** but the receipt number. It names no ballot and touches none; what the watermark means -- what
may be committed, which reads a round confirms -- is the protocol's. It keeps nothing, so no bound applies to it.

## 12. `ExamineClaim`

**Carries:** `electorate`, a list of members; `threshold`, a number; `voters`, a list of members presented as a
quorum -- a certificate's signers, once the protocol has verified their signatures. A claim names no ballot: it may
be of a question this instance never opened, or has closed. The order of either list does not matter, and `voters`
may name a member more than once, or one outside `electorate`
([`P1-ADR-AClaimIsExaminedAsFacts`](../docs/ADRs/P1-ADR-AClaimIsExaminedAsFacts.md)).

**Checked in this order:**

| row | situation | output |
|---|---|---|
| `empty-electorate` | `electorate` is empty | `CommandRejected(EmptyElectorate)` |
| `repeated-member` | `electorate` names a member more than once | `CommandRejected(RepeatedMember { member })`, the lowest such member |
| `threshold-out-of-range` | `threshold` is 0, or above the number of members in `electorate` | `CommandRejected(ThresholdOutOfRange { threshold })` |
| `claim-examined` | otherwise | `ClaimExamined { counted, outsiders, repeated, reached }` |

**Examined:** the answer is facts, never a verdict.
- `counted` lists the members of `electorate` that `voters` names, each once, in ascending order.
- `outsiders` lists the voters not in `electorate`, each once, in ascending order.
- `repeated` lists the voters `voters` names more than once, members and outsiders alike, each once, in ascending
  order.
- `reached` is whether the members counted number at least `threshold`.

A repeated voter counts once, and an outsider not at all. Whether a repeat or an outsider rejects the claim is the
protocol's: one protocol may pass a claim with an outsider among its voters and refuse one with a repeat, another
refuse any outsider, and each rule reads these facts.

**Changes nothing** but the receipt number. It names no ballot and touches none. It keeps nothing, so no bound
applies to it.

## 13. `CloseBallot`

**Carries:** `ballot`. A close before a point (§10) fits a protocol that decides in order. One that runs several
questions side by side, each in rounds of its own, and settles them out of order cannot close one question's rounds
before a point without closing every lower question still running. It closes the ballots it is done with one at a
time ([`P1-ADR-ABallotClosedAloneIsForgotten`](../docs/ADRs/P1-ADR-ABallotClosedAloneIsForgotten.md)).

| row | situation | output |
|---|---|---|
| `ballot-closed` | `ballot` is below the close point | `CommandRejected(BallotClosed)` |
| `ballot-not-open` | `ballot` is not open | `CommandRejected(BallotNotOpen)` |
| `ballot-forgotten` | otherwise | `BallotForgotten` |

**Forgotten:** the ballot is no longer open, and its record is gone. Every other ballot is left as it was, and the
close point does not move. The ballot no longer counts toward the bound on open ballots (§2).

**Nothing of it is kept.** The books remember only the close point (§4), so a ballot closed alone is not below it,
and the rows that meet it say it is not open, not that it is closed. It may be opened again, and is then counted
afresh, its tally empty. That is forgetting, as a restart forgets, and safe for the same reason (§4): a quorum it
reaches afresh is of votes its members cast in it, and only a member that voted two choices can be counted for both.
Which ballots the protocol has closed alone, and whether it opens one again, is the protocol's. Once a close moves
the point past such a ballot, it is closed, as every ballot below the point is.

## 14. `ShowVoters`

**Carries:** `ballot`; `choice`, the choice whose voters are asked for. **Changes nothing** but the receipt number. A
protocol that needs one choice's voters -- whether they reach its quorum, or who they are, to name them in a
certificate -- asks for them alone, not for the ballot's whole record (§7).

| row | situation | output |
|---|---|---|
| `choice-too-long` | a `choice` bound is given, and `choice` has more bytes than it | `CommandRejected(ChoiceTooLong { bound })`, the bound |
| `ballot-closed` | `ballot` is below the close point | `CommandRejected(BallotClosed)` |
| `ballot-not-open` | `ballot` is not open | `CommandRejected(BallotNotOpen)` |
| `voters-shown` | otherwise | `VotersShown { voters }`, the choice's voters in the ballot, in ascending order |

**A choice no member voted for has no voters.** It is not in the tally (§4), and the answer is `VotersShown` with
none, not a refusal. The answer says nothing of the thresholds: the count is how many voters there are, and a
threshold is reached only by a vote (§6).

**A choice too long is refused before the books are read**, as a vote carrying it is (§6): the command's own size,
checked as every command's is. No choice longer than the bound is ever counted.

## 15. `CountVoters`

**Carries:** `ballot`; `choice`, the choice whose voters are counted. **Changes nothing** but the receipt number. A
protocol that needs only how many members voted for a choice -- whether they reach its quorum yet -- asks for the
count, not for the voters themselves (§14), which it needs only to name them once they do.

| row | situation | output |
|---|---|---|
| `choice-too-long` | a `choice` bound is given, and `choice` has more bytes than it | `CommandRejected(ChoiceTooLong { bound })`, the bound |
| `ballot-closed` | `ballot` is below the close point | `CommandRejected(BallotClosed)` |
| `ballot-not-open` | `ballot` is not open | `CommandRejected(BallotNotOpen)` |
| `voters-counted` | otherwise | `VotersCounted { count }`, how many voters the choice has in the ballot |

**The count is how many voters `ShowVoters` would name.** Asked of the same books, the two answer alike: the count is
the number of voters `ShowVoters` lists, zero for a choice no member voted for, which is not in the tally (§4). Like
it, the answer says nothing of the thresholds: a threshold is reached only by a vote (§6).

**A choice too long is refused before the books are read**, as `ShowVoters` refuses it (§14), and in the same row
order.

## 16. Not yet

Every slice the implementation plan set, retired since, is in 0.5.0; 0.6.0 adds closing one ballot at a time,
0.7.0 one choice's voters, and 0.8.0 their count. Each later version only adds
([`P1-ADR-EverySliceOnlyAdds`](../docs/ADRs/P1-ADR-EverySliceOnlyAdds.md)).

**Later, when a protocol asks:**
- restoring an instance from a checkpoint, under a new incarnation;
- withdrawing a vote;
- an answer that a threshold can no longer be reached;
- weights, joint consensus and federated quorums, as new forms of the quorum.

## 17. Conformance

**A vector is an initial state, steps, and a final state.** The initial state is an origin: fresh, with the bounds it gives. Each
step is a command and the receipt it must be answered with. The final state is the checkpoint a `ShowBooks` issued
after the last step must answer: its own receipt numbered one more than the last step's, so its next receipt
number is one more again.

**Each vector names the rows of the matrix it exercises.** Every vector is valid against the schema's `vector`, the
matrix against its `matrix`, and [`released.json`](released.json) against its `released`. Every row of the matrix
is exercised by at least one vector.

**Released vectors are kept.** `released.json` lists every vector of every released version by its file's name and
the SHA-256 digest of its bytes. A listed vector is never removed or edited.

**An implementation conforms** when:
1. created from each vector's origin with an observer that does nothing and given each step's command in turn, it
   answers each with the step's receipt, and the closing `ShowBooks` with the final state;
2. created with an observer that keeps what it is told, it has reported each of those calls with the receipt it
   answered, in order, and nothing else.
