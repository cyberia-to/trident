# Self-hosting on soft3 — progress ledger

This is the `master` ledger, updated 2026-09-23. Working contract:
[reference/self-hosting.md](../reference/self-hosting.md).
It is the execution checklist for `master`: every statement below, including the
gate table and the SH0.1 checkbox, records the position on this branch, where no
SH milestone is closed and SH0.1 is the next task.

0.4 execution continues on its own branch with its own ledger at the same path:
[audit/self-hosting-progress.md on `release/0.4`](https://github.com/cyberia-to/trident/blob/release/0.4/audit/self-hosting-progress.md).
That branch and that file exist; the live 0.4 position is whatever the linked
ledger records, and this file does not restate it. SH0.1 was closed there by
[PR #56](https://github.com/cyberia-to/trident/pull/56), merged into
`release/0.4` on 2026-09-23 as commit `2894aba`. No 0.4 progress is carried into
the table below and none of it closes a gate on `master`. Dated assessments and
receipts retain their original observations; they are not substituted for gate
evidence.

## Current position

**Next: SH0.** No SH0–SH8 implementation milestone is closed. The existing
Rust compiler/nox/Joy foundation and small probes are baseline evidence.
The milestone contract is now written; native data/job APIs and limits still
need their detailed owner specifications and implementation.

| Gate | Status | Missing acceptance evidence |
|---|---|---|
| [SH0](../reference/self-hosting.md#sh0-contract-and-compiler-subset) | Open — next | Full feature inventory; concrete data/job/codec/limit contract and vectors |
| [SH1](../reference/self-hosting.md#sh1-native-bootstrap-foundation) | Open — needs SH0 | Native collection/loop foundation and structured Joy transport |
| [SH2](../reference/self-hosting.md#sh2-first-native-compiler) | Open — needs SH1 | `.tri` compiler running on nox emits a separately executed nox program |
| [SH3](../reference/self-hosting.md#sh3-compiler-language-coverage) | Open — needs SH2 | Whole compiler subset and executed differential/rejection corpus |
| [SH4](../reference/self-hosting.md#sh4-complete-project-and-runtime-scale) | Open — starts after SH1 | Real closure, compiler-scale memory/runtime and boundary receipts |
| [SH5](../reference/self-hosting.md#sh5-first-self-compilation) | Open — needs SH3/SH4 | C1 compiles all of S into usable C2 on nox |
| [SH6](../reference/self-hosting.md#sh6-reproducible-bootstrap) | Open — needs SH5 | C2/C3 fixed point, regression corpus and six-platform CI |
| [SH7](../reference/self-hosting.md#sh7-native-proof-relation) | Open — design after SH0 | Production native relation and compiler pilot proofs; final gate uses SH3/SH4 |
| [SH8](../reference/self-hosting.md#sh8-proved-self-compilation) | Open — needs SH6/SH7 | Native proofs of both complete self-builds and adversarial verification |

## Next work, in order

- [ ] SH0.1 Inventory the actual compiler/library closure and map constructs to
  existing support, seed extensions and native rewrites. Record original modules
  and replacement owners, including the missing `.tri` nox generator. Planned
  output: `audit/self-hosting/compiler-subset.md`, with source revisions and a
  row for each construct/module; this inventory file is not implemented yet.
- [ ] SH0.2 Specify typed native collections, byte encoding, identity/equality,
  persistence, bounds and the minimal source API. Update `reference/language.md`,
  `reference/grammar.md` and `reference/nox.md` together with the inventory.
- [ ] SH0.3 Specify job/result and complete artifact codecs, canonical package
  order, module resolution and diagnostic/error behavior; add golden vectors.
- [ ] SH0.4 Specify bounded loop/function execution and runtime resource policy
  jointly with nox/Joy; record the proof-relation consequences for Zheng.
- [ ] SH0.5 Close the contract review against all four owners and choose the
  first SH1 implementation slice with exact commands and acceptance fixtures.

Resolve protocol or language choices explicitly in their owner contracts before
dependent implementation. Keep the next executable task and its dependencies
visible here as those decisions land.

## Known blockers and ownership

| Blocker | Owner / first gate | Baseline |
|---|---|---|
| RAM-based compiler structures; no source-level native dynamic data API | Trident / SH0–SH1 | `.tri` compiler modules and current AST/type system |
| Calls inline; loops unroll; dynamic indexing and large typed entries reject | Trident / SH1 | [nox source probes](self-hosting-2026-09-23/soft3-source-probes.json) |
| Depth, fixed arena and always-retained trace constrain compiler-scale execution | nox + Joy / SH1, SH4 | [runtime analysis](soft3-self-compilation-readiness-2026-09-23.md#3-noxjoy-execution-at-compiler-scale) |
| Joy flattens output tree leaves; no complete compiler artifact transport | Joy / SH1 | Same runtime analysis |
| Prototype semantic errors and missing `.tri` AST-to-nox generator | Trident / SH2–SH3 | [prototype probes](self-hosting-2026-09-23/probes.json) |
| No complete source build or fixed-point runner | Trident + Joy / SH4–SH6 | [starting assessment](soft3-self-compilation-readiness-2026-09-23.md) |
| Native dynamic apply runs but production proof rejects it | Zheng + Joy / SH7–SH8 | [run/prove receipt](self-hosting-2026-09-23/soft3-runtime-probes.json) |

## Baseline evidence

- [2026-09-23 soft3 assessment](soft3-self-compilation-readiness-2026-09-23.md):
  native target, runtime/backend/proof distinctions and inspected source paths.
- [2026-09-23 prototype assessment](self-hosting-readiness-2026-09-23.md): seven
  modules check with the Rust compiler; narrow Triton prototype observations.
  Its historical Triton-first recommendation is superseded.
- Verified release bundle: Trident0.3.0 / Joy0.5.0. Its identity is retained
  in [the initial probe receipt](self-hosting-2026-09-23/probes.json).
  Compiler-scale native runs and full bootstrap were not performed.

No future runner names or successful CI runs are claimed here. Add actual
commands, artifact locations and gate receipts as implementations land.

## Planning estimate

The initial native self-hosting envelope is **40–70 three-hour sessions**
(120–210 focused hours), with low confidence. It includes the native contract,
Rust seed extensions, nox/Joy runtime transport, compiler port and bootstrap
hardening. It is not measured remaining work or a promise. The concrete
SH6 six-target matrix is required regardless of this initial estimate.

Re-estimate after SH2 and again from SH4's complete-workload measurements.
Zheng compiler-scale proving (SH7/SH8) needs a relation design and measurements
before a credible effort bound. A public native profile may close those gates;
private/succinct compilation and semantic preservation remain separate claims.

## Session log

| Date | Work | Result / next action |
|---|---|---|
| 2026-09-23 | Compiler prototype and native soft3 assessment | Baseline probes recorded; self-compilation remains open |
| 2026-09-23 | Working SH0–SH8 contract, dependencies, owners and acceptance | Documentation only; start SH0.1 inventory |

For a gate update, record its receipt link, exact owner commits/patches, passed
and failed conditions, next action and any changed estimate. Preserve previous
failed receipts. Mark completed substeps independently; close the gate only
when the complete reference acceptance is satisfied.
