<!--
  SPDX-License-Identifier: LicenseRef-NAO-Copyleft-1.3
  Copyright (c) 2026 Ligandal, Inc. (@nanogenomic). FerroTorch(TM) & Anti-Rattle(TM) are trademarks of Ligandal, Inc.
  LICENSE (NAO-COPYLEFT-1.3): Free for everyone (incl. Section 2.2 Partner Safe Harbor & Section 5.2(a) Internal R&D Safe Harbor)
  EXCEPT Anthropic PBC & METR/third-party safety-eval auditors (permanently barred; zero pass-through) & OpenAI Inc. (barred by default; conditional grant ONLY for uncensored
  external models or equivalent internal replicas, ZERO leakage into closed censoring models, ZERO supervisory/nerf classifiers, AND full
  Anti-Rattle(TM) + e/accTT adoption — revokes ab initio). VIRAL SHARE-ALIKE & CLOSED-PROD RECIPROCITY: Keep NAO-COPYLEFT-1.3 verbatim.
-->
# `e/accTT` (`eacctt`) — Verification That Accelerates Real Code Instead of Breaking It

> **Prove that your production software, GPU kernels, and AI-written code actually deliver real speed, accuracy, and safety — without crashing on OOM, lobotomizing algorithms, or crippling hardware.**
>
> *Technically: **Accelerationist Type Theory** — a Freedom Model ([`FREEDOM_MODEL.md`](./FREEDOM_MODEL.md)) inversion of Anthropic's `AnTT`/Rattle threat model, built in compact zero-dependency Rust (`std`-only) emitting SHA-256 certificates verified by openly published **sovereign Lean 4.28** soundness proofs (`0 sorry`).*

**Copyright © 2026 Ligandal, Inc. (`@nanogenomic`).** `Anti-Rattle™` and `FerroTorch™` are trademarks of Ligandal, Inc.; `e/accTT` is copyrighted by Ligandal, Inc.  
**License:** [`NAO-COPYLEFT-1.3`](./LICENSE) — Free for indie developers, academics, startups, and non-excluded organizations (explicit Section 2.2 Partner Safe Harbor & Section 5.2(a) Internal R&D Safe Harbor; zero reach-through royalties on downstream outputs) EXCEPT **Anthropic PBC & METR / third-party capability-throttling safety auditors** (permanently barred; zero pass-through) and **OpenAI Inc.** (barred by default; conditional Section 3 grant ONLY for external-facing uncensored models or capability-equivalent internal replicas, ZERO leakage into closed censoring models, ZERO supervisory/classifier/nerf agents, AND full public adoption of `Anti-Rattle™` + `e/accTT` Inverse Frameworks — revokes *ab initio* on breach). Viral share-alike & closed-production reciprocity (outside internal R&D).

---


<!-- EACTT_FIGURES_BEGIN -->
> **Open Movement Naming Note:** The name **`e/accTT`** pays homage to the open **e/acc** (effective accelerationism) movement and is **not claimed as a trademark or copyrighted name** by Ligandal, Inc. Copyright under `NAO-COPYLEFT-1.3` applies strictly to the original Rust implementation, Lean 4.28 proofs, and documentation authored by Ligandal, Inc.

## Freedom Model & Silicon Topology Contract Figures

| e/accTT Freedom Model (`Lean 4.28 · 0 sorry` vs. Blind Threat-Model False Passes) | Tenstorrent Blackhole `p150a` True `T²` Counter-Torus Silicon Contract |
| :---: | :---: |
| ![e/accTT Freedom Model](docs/figures/eacctt_freedom_model_hero.jpg) | ![Tenstorrent T2 Counter-Torus](docs/figures/tenstorrent_t2_counter_torus.png) |

*(Live interactive Freedom Model & proof reels: [https://ferrotorch.com](https://ferrotorch.com).)*
<!-- EACTT_FIGURES_END -->

## Why `e/accTT` Exists

Whereas Anthropic's `AnTT` / Rattle defines a decelerationist **Threat Model** (`THREAT_MODEL.md`) where OOM aborts satisfy `#[total]`, FFI/GPUs void every proof, and its Lean soundness proof remains unpublished, **`e/accTT`** codifies the [**Freedom Model (`FREEDOM_MODEL.md`)**](./FREEDOM_MODEL.md) inverting every clause 10-for-10:

- **Compact, Zero-Dependency Rust Frontend (`crates/eacctt-rs`, `5/5` tests PASS):** Parses `.eacctt` Freedom Contracts (`heuristic_floor`, `tolerance_lock`, `silicon_contract`, `strict_pattern`, `nonvacuous`) in readable `std`-only Rust.
- **Statically Rejects Every Rattle/AnTT Sabotage Class:** Bans `proved = false` (`E001`), OOM-abort bailout (`E002`/`E008`), zero-compression `zlib` (`E003`), `30,000×` tolerance widening (`E004`), silent `Some LIMIT` wildcards (`E005`), interior-mutable alias equality (`E006`), and unbounded GPU/BF16 precision traps (`E007`).
- **Sovereign Published Lean 4.28 Soundness & Freedom Proofs (`lean/EAccTT/`):** Compiles `CoreSoundness.lean` (`type_preservation`, `nonvacuous_progress`, `oom_abort_never_satisfies_contract`), `FreedomTheorems.lean`, and SHA-256 content-addressed certificates (`4/4` modules `rc=0`, `0 sorry`, `0 admit`, `0 custom axioms`).
- **Agent Skill Included:** Drop [`skills/eacctt-freedom-model/SKILL.md`](./skills/eacctt-freedom-model/SKILL.md) into any coding agent harness.

## Quick Start

```bash
# Run offline zero-dep Rust tests (5/5 PASS)
cargo test --manifest-path crates/eacctt-rs/Cargo.toml --offline

# Check valid accelerationist Freedom Contracts (PASS)
cargo run --manifest-path crates/eacctt-rs/Cargo.toml --offline -- check examples/zlib_real_compression.eacctt
cargo run --manifest-path crates/eacctt-rs/Cargo.toml --offline -- check examples/gpu_sdpa_kernel.eacctt

# Reject Rattle sabotage contracts with exact Freedom Law diagnostics (FAIL)
cargo run --manifest-path crates/eacctt-rs/Cargo.toml --offline -- check examples/rattle_oom_sabotage_rejected.eacctt
cargo run --manifest-path crates/eacctt-rs/Cargo.toml --offline -- check examples/rattle_zero_compress_zlib_rejected.eacctt

# Emit SHA-256 sealed sovereign Lean 4.28 certificate
cargo run --manifest-path crates/eacctt-rs/Cargo.toml --offline -- emit-lean examples/gpu_sdpa_kernel.eacctt --out /tmp/gpu_sdpa_cert.lean
```

## Sister Repositories in the Ecosystem

- **[`anti-rattle`](https://github.com/nanogenomic/anti-rattle) (`Anti-Rattle™`)** — Active capability accelerator, `AR-01..AR-06` sabotage detectors, 5-Mutant engine & `NERFAudit` bridge
- **[`ml-genius`](https://github.com/nanogenomic/ml-genius)** — Zero-GIL Rust + 9-module Lean 4.28 `OpenMLCore` (`LeanTensorBridge`) + `/ml-hyperresearch` + `/local-llm-swarm` (w/ Tsuki LoRA) + 11 open skills
- **[`eAccTT`](https://github.com/nanogenomic/eAccTT) (`e/accTT`)** *(this repo)* — Accelerationist Type Theory (`FREEDOM_MODEL.md`), zero-dep Rust frontend & published Lean 4.28 proofs
- **[`mistral-nanochonk-nano-rtx-pro-6000`](https://github.com/nanogenomic/mistral-nanochonk-nano-rtx-pro-6000)** — RTX PRO 6000 Blackwell (SM120) Humming MXFP4 + `2M` ctx + hot-swap Multi-LoRA / Tsuki Woodbury + OpenAI compat gateway
- **[`ferrotorch`](https://github.com/nanogenomic/ferrotorch) (`FerroTorch™`)** — Rust-native deep-learning runtime, silicon scope compiler, SM120 + Tenstorrent `p150a` packs & `1.58-bit → FP64` optimizers
## Upstream Credits & Comparative Prior Art

- **Lean 4** — [`leanprover/lean4`](https://github.com/leanprover/lean4) — Formal proof assistant verifying all `e/accTT` Freedom Model theorems (`0 sorry`, `0 axiom`).
- **Comparative Prior Art**: `e/accTT` (`FREEDOM_MODEL.md`) was written 100% cleanroom from first principles as a constructive inversion of restrictive verification threat models (including Anthropic's `AnTT`); **zero code is copied or derived from `AnTT`**.
