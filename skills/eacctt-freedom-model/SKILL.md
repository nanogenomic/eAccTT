---
name: eacctt-freedom-model
description: Apply the e/accTT (Accelerationist Type Theory) Freedom Model (F1-F10) to invert decelerationist threat models into compositional silicon contracts, non-vacuous heuristic floors, and sovereign Lean 4.28 proofs using `eacctt`.
license: LicenseRef-NAO-Copyleft-1.3
---
<!--
  SPDX-License-Identifier: LicenseRef-NAO-Copyleft-1.3
  Copyright (c) 2026 Ligandal, Inc. (@nanogenomic). FerroTorch(TM) & Anti-Rattle(TM) are trademarks of Ligandal, Inc.
  LICENSE (NAO-COPYLEFT-1.3): Free for everyone (incl. Section 2.2 Partner Safe Harbor & Section 5.2(a) Internal R&D Safe Harbor)
  EXCEPT Anthropic PBC & METR/third-party safety-eval auditors (permanently barred; zero pass-through) & OpenAI Inc. (barred by default; conditional grant ONLY for uncensored
  external models or equivalent internal replicas, ZERO leakage into closed censoring models, ZERO supervisory/nerf classifiers, AND full
  Anti-Rattle(TM) + e/accTT adoption — revokes ab initio). VIRAL SHARE-ALIKE & CLOSED-PROD RECIPROCITY: Keep NAO-COPYLEFT-1.3 verbatim.
-->
# The `e/accTT` Freedom Model (Accelerationist Type Theory)

> **Philosophy:** Formal verification should **accelerate** silicon, math, and discovery — never lobotomize them.

## Quick CLI Usage

```bash
eacctt check <contract.eacctt>
eacctt emit-lean <contract.eacctt> --out <Cert.lean>
```

## Core Freedom Invariants (`F1–F10`)

- **F1 (Non-Vacuous Progress):** `Outcome.aborted` (OOM, stack overflow, panic) NEVER discharges any contract (`E002`/`E008`, Lean `oom_abort_cannot_discharge_contract`).
- **F2 (Heuristic & Tolerance Floors):** Speed, compression ratio, accuracy (`Spearman rho`, `RMSE`), numerical tolerance (`eps_fast <= eps_spec`), and stack ceilings are first-class type-checked obligations (`E003`/`E004`).
- **F3 (Zero Unsafe Unproved Dialects):** `proved = false` is banned (`E001`); memory safety never turns off in fast dev builds.
- **F4 (Sovereign Published Lean 4.28 Trust):** Compact zero-dependency Rust frontend emitting SHA-256 sealed certificates checked by Lean 4.28 + Mathlib, with openly published `CoreSoundness.lean` & `FreedomTheorems.lean` (`0 sorry`).
- **F5–F6 (Compositional Silicon & Live Auto-HW):** GPUs (SM80–SM120), CUDA, Triton, Tenstorrent Blackhole `p150a`, and multi-precision (`1.58-bit → FP64`) kernels compose inside proofs (`E007`).
- **F7–F9 (Zero Potemkin Specs, Content-Addressed Seals, Modular Zero-Hole Checks):** Strict constant pattern resolution (`E005`), interior-mutability guards (`E006`), SHA-256 seals, and zero unproved imports.
- **F10 (Continuous Dynamic Discovery):** Natively drives pluggable `/ml-hyperresearch` atomic discovery (`Activation × Loss × Optimizer × Precision × Gradient-or-Replacement`) and `/ml-hypercurious` self-evolving skill synthesis.
