# P1-ADR-EverySliceOnlyAdds

- **Status:** Accepted -- agreed 2026-11-16 as the implementation plan's §1 and §5, recorded here on 2026-12-06, when
  the owner retired the plan, every slice built
- **Date:** 2026-12-06
- **Priority:** P1 (derived)

## Context

Cartel was built in five slices, each a release -- ballots, closing, the watermark, the bounds and claims -- and two
items of the plan's "later" since, closing one ballot at a time and one choice's voters, in the order its
implementation plan set. The plan is retired:
[`../history/[IMPLEMENTED] IMPLEMENTATION-PLAN.md`](../history/%5BIMPLEMENTED%5D%20IMPLEMENTATION-PLAN.md) is the
record of that order. Two of its parts still bind every release: the rules that keep a release additive, and the
routine a slice follows.

## Decision

Released vectors are never removed or edited
([`P1-ADR-TheQuorumShapeIsLeftOpen`](P1-ADR-TheQuorumShapeIsLeftOpen.md)). A later slice therefore never changes what
an earlier one answers. Five rules hold every slice to that:

1. **A slice only adds:**
   - commands, outputs and rejections;
   - origins, construction parameters and checkpoint fields.

   It never changes one that exists.
2. **A slice adds rows to an existing command only for situations its own additions create.** For example, a ballot
   below the close point exists only once closing does.
3. **A field added later is optional, and its absence reproduces the earlier behaviour:** no close point, no bound.
4. **Every released vector passes unchanged on every later version.** `spec/released.json` lists them by id and
   digest, and the conformance tier fails on one missing or changed.
5. **A command lands complete,** every situation it has, in one slice. That is why choices, equivocation and
   several thresholds are in slice 1: added later, they would change what casting a vote answers.

In the crate, each slice adds a command's rows in a file of its own, as beggar's `opening_rows.rs` and
`partial_rows.rs`, so the dispatch gains an arm and nothing else is edited.

## Forcing constraints / Evidence

**A log outlives the release that wrote it.** A protocol replays its log on a later release; if that release answered
an earlier command differently, the log would no longer rebuild the books
([`P1-ADR-TheLogIsTheRecord`](P1-ADR-TheLogIsTheRecord.md)).

**A command added in parts changes its answers.** A situation added later to a command would change what it answered
before, so a command lands with every situation it has.

## Enforcement

Each slice's routine:

1. **The specification first.** The prose, the matrix's rows, the schema, the vectors, and `released.json` at the
   release.
2. **The specification's model,** answering the new vectors.
3. **The crate, test first.** Each test is seen failing before its code exists.
4. **Every tier the slice touches:** unit, conformance, exhaustive matrix, property, cluster simulation, replay,
   memory.
5. **Stages 1 and 2 green,** 100% coverage under every tier and under the vectors alone.
6. **The release:** the version, the changelog, the tag. Publishing on crates.io is the owner's call.

Mutation testing is the house's sentinel, run on its own server against what is pushed; its survivors are answered
in a round of their own.

## Related

[P1-ADR-TheQuorumShapeIsLeftOpen](P1-ADR-TheQuorumShapeIsLeftOpen.md) -- the four guards that keep a later quorum
shape additive; [P0-ADR-SpecificationIsNormativeCrateIsReference](P0-ADR-SpecificationIsNormativeCrateIsReference.md)
-- why the specification comes first; [P2-ADR-TestingLadder](P2-ADR-TestingLadder.md) -- the tiers a slice touches.
