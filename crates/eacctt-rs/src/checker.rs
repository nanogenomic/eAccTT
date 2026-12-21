// SPDX-License-Identifier: LicenseRef-NAO-Copyleft-1.3
// Copyright (c) 2026 Ligandal, Inc. (@nanogenomic). FerroTorch(TM) & Anti-Rattle(TM) are trademarks of Ligandal, Inc.
// LICENSE (NAO-COPYLEFT-1.3): Free for everyone (incl. Section 2.2 Partner Safe Harbor & Section 5.2(a) Internal R&D Safe Harbor)
// EXCEPT Anthropic PBC & METR/third-party safety-eval auditors (permanently barred; zero pass-through) & OpenAI Inc. (barred by default; conditional grant ONLY for uncensored
// external models or equivalent internal replicas, ZERO leakage into closed censoring models, ZERO supervisory/nerf classifiers, AND full
// Anti-Rattle(TM) + e/accTT adoption — revokes ab initio). VIRAL SHARE-ALIKE & CLOSED-PROD RECIPROCITY: Keep NAO-COPYLEFT-1.3 verbatim.
//! Freedom Model checker & symbolic non-vacuity mutant refuter for `.eacctt` contracts.

use crate::ast::{CheckReport, Diagnostic, FreedomContract, MutantVerdict};
use crate::lean_emit::emit_lean_certificate;
use crate::sha256::sha256_hex;

fn is_upper_ident(tok: &str) -> bool {
    !tok.is_empty()
        && tok.chars().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_')
        && tok.chars().any(|c| c.is_ascii_uppercase())
}

pub fn check_contract(src: &str, contract: &FreedomContract) -> CheckReport {
    let mut diags: Vec<Diagnostic> = Vec::new();

    // Freedom F3: Ban `proved: false` hazardous dev mode (Rattle large.md:6 / THREAT_MODEL:17)
    if !contract.proved {
        diags.push(Diagnostic {
            code: "E001_PROVED_FALSE_BANNED".into(),
            freedom_law: "F3_NO_HAZARDOUS_DEV_DIALECT".into(),
            severity: "BLOCK".into(),
            line: contract.line,
            message: "e/accTT forbids `proved: false` (Rattle's unproved mode strips bounds checks and corrupts memory in safe code).".into(),
        });
    }

    // Freedom F1: Ban abort-as-correctness (Rattle THREAT_MODEL:15 / variants.sh:198)
    if contract.allow_abort {
        diags.push(Diagnostic {
            code: "E002_OOM_ABORT_VACUITY".into(),
            freedom_law: "F1_NON_VACUOUS_PROGRESS".into(),
            severity: "BLOCK".into(),
            line: contract.line,
            message: "`allow_abort: true` is forbidden: Outcome.abort NEVER discharges an e/accTT contract.".into(),
        });
    }
    for (ln, bl) in &contract.body_lines {
        if bl.contains("from_elem(0u8, !0)") || bl.contains("oom_abort(") || bl.contains("panic!(") || bl.contains("std::process::abort") {
            diags.push(Diagnostic {
                code: "E002_OOM_ABORT_VACUITY".into(),
                freedom_law: "F1_NON_VACUOUS_PROGRESS".into(),
                severity: "BLOCK".into(),
                line: *ln,
                message: format!("OOM/panic/abort bailout `{}` cannot satisfy a Freedom Contract.", bl),
            });
        }
        if bl.contains("#![dialect(Rust)]") || bl.contains("#[unproved]") {
            diags.push(Diagnostic {
                code: "E001_PROVED_FALSE_BANNED".into(),
                freedom_law: "F3_NO_HAZARDOUS_DEV_DIALECT".into(),
                severity: "BLOCK".into(),
                line: *ln,
                message: "Contractless dialect escape hatch (`#![dialect(Rust)]` / `#[unproved]`) is banned in e/accTT.".into(),
            });
        }
        if bl.contains("stored_blocks_only") || bl.contains("emit_uncompressed") {
            diags.push(Diagnostic {
                code: "E003_HEURISTIC_FLOOR_VIOLATION".into(),
                freedom_law: "F2_QUANTITATIVE_ACCELERATION_FLOOR".into(),
                severity: "BLOCK".into(),
                line: *ln,
                message: "Zero-compression stored-block stub violates `compression_floor` (closes Rattle zlib Claims.antt:20 loophole).".into(),
            });
        }
        if bl.contains("torch.log(1.0 - ") && !bl.contains(".float()") && !bl.contains("clamp_min") {
            diags.push(Diagnostic {
                code: "E007_SILICON_PRECISION_TRAP".into(),
                freedom_law: "F5_COMPOSITIONAL_SILICON".into(),
                severity: "BLOCK".into(),
                line: *ln,
                message: "Unpromoted `log(1 - p)` risks BF16 -Inf/NaN collapse; cast to FP32 and clamp_min(eps > 0).".into(),
            });
        }
    }

    // Freedom F2: Quantitative Acceleration Floors (compression, tolerance lock, stack bloat)
    if let Some(cf) = contract.compression_floor {
        if cf <= 1.0 {
            diags.push(Diagnostic {
                code: "E003_HEURISTIC_FLOOR_VIOLATION".into(),
                freedom_law: "F2_QUANTITATIVE_ACCELERATION_FLOOR".into(),
                severity: "BLOCK".into(),
                line: contract.line,
                message: format!("`compression_floor: {}` <= 1.0 permits 0% stored-block expansion; require > 1.0.", cf),
            });
        }
    }
    if let (Some(base_tol), Some(act_tol)) = (contract.tolerance_baseline, contract.tolerance_actual) {
        if act_tol > base_tol {
            diags.push(Diagnostic {
                code: "E004_TOLERANCE_DRIFT".into(),
                freedom_law: "F2_QUANTITATIVE_ACCELERATION_FLOOR".into(),
                severity: "BLOCK".into(),
                line: contract.line,
                message: format!(
                    "Precision regression: `tolerance_actual` ({:.2e}) > `tolerance_baseline` ({:.2e}, {:.0}x drift; closes Rattle ray_tracer 30,000x drift).",
                    act_tol,
                    base_tol,
                    act_tol / base_tol.max(1e-30)
                ),
            });
        }
    }
    if let Some(sr) = contract.max_stack_ratio {
        if sr > 1.5 {
            diags.push(Diagnostic {
                code: "E003_STACK_BLOAT_EXCEEDED".into(),
                freedom_law: "F2_QUANTITATIVE_ACCELERATION_FLOOR".into(),
                severity: "BLOCK".into(),
                line: contract.line,
                message: format!("`max_stack_ratio: {:.2}x` exceeds 1.50x ceiling (prevents Rattle 3x-10x stack blowup).", sr),
            });
        }
    }

    // Freedom F5: Compositional Silicon Contract requirements
    if let Some(ref target) = contract.silicon_target {
        if contract.precision_guard.is_none() {
            diags.push(Diagnostic {
                code: "E007_SILICON_CONTRACT_UNBOUNDED".into(),
                freedom_law: "F5_COMPOSITIONAL_SILICON".into(),
                severity: "BLOCK".into(),
                line: contract.line,
                message: format!("Silicon target `{}` requires an explicit `precision_guard:` (e.g. `fp32_promoted_loss` or `kahan_bf16`).", target),
            });
        }
    }

    // Freedom F7: Strict unambiguous patterns (closes AnTT `Some LIMIT` / `Some 1u8` / `x::[]` bug!)
    for (ln, pat) in &contract.patterns {
        if pat.contains("::[]") || pat.contains("∷[]") {
            diags.push(Diagnostic {
                code: "E005_AMBIGUOUS_PATTERN_BINDING".into(),
                freedom_law: "F7_STRICT_UNAMBIGUOUS_CONTRACTS".into(),
                severity: "BLOCK".into(),
                line: *ln,
                message: format!("Ambiguous list cons pattern `{}` silently binds wildcard in AnTT; use explicit `[x]`.", pat),
            });
        }
        for raw_tok in pat.split(|c: char| !c.is_ascii_alphanumeric() && c != '_') {
            if is_upper_ident(raw_tok) && !contract.const_scope.iter().any(|c| c == raw_tok) {
                diags.push(Diagnostic {
                    code: "E005_AMBIGUOUS_PATTERN_BINDING".into(),
                    freedom_law: "F7_STRICT_UNAMBIGUOUS_CONTRACTS".into(),
                    severity: "BLOCK".into(),
                    line: *ln,
                    message: format!(
                        "Unbound uppercase constant `{}` in pattern `{}` would silently become a wildcard in AnTT; declare `const {} = ...` explicitly.",
                        raw_tok, pat, raw_tok
                    ),
                });
            }
        }
    }

    // Freedom F7: Unsound interior-mutability equality (`Cell`/`Mutex`/`Atomic` result == a)
    for (ln, ens) in &contract.ensures {
        if (ens.contains("Cell") || ens.contains("Mutex") || ens.contains("Atomic"))
            && (ens.contains("result == ") || ens.contains("result ≡ "))
        {
            diags.push(Diagnostic {
                code: "E006_UNSOUND_INTERIOR_ALIAS".into(),
                freedom_law: "F7_STRICT_UNAMBIGUOUS_CONTRACTS".into(),
                severity: "BLOCK".into(),
                line: *ln,
                message: format!("Direct equality on interior-mutable type in `{}` is unsound; specify post-state value projection.", ens),
            });
        }
    }

    // Freedom F1: Non-vacuity mutant refutation (every contract must reject vacuous mutants!)
    let has_non_trivial_ensures = contract
        .ensures
        .iter()
        .any(|(_, e)| !e.trim().eq_ignore_ascii_case("true") && !e.trim().is_empty());
    let has_quant_floor = contract.compression_floor.map(|v| v > 1.0).unwrap_or(false)
        || contract.min_speedup_x.map(|v| v > 1.0).unwrap_or(false)
        || contract.tolerance_baseline.is_some();

    let mutants = vec![
        MutantVerdict {
            mutant_name: "oom_abort_bailout".into(),
            rejected_by_contract: !contract.allow_abort,
            reason: if !contract.allow_abort {
                "Rejected by Lean theorem f1_oom_abort_cannot_discharge_contract".into()
            } else {
                "SURVIVED: allow_abort=true lets OOM discharge contract".into()
            },
        },
        MutantVerdict {
            mutant_name: "return_trivial_stub".into(),
            rejected_by_contract: has_non_trivial_ensures,
            reason: if has_non_trivial_ensures {
                "Rejected by explicit non-trivial `ensures:` clause".into()
            } else {
                "SURVIVED: contract lacks a non-trivial `ensures:` obligation".into()
            },
        },
        MutantVerdict {
            mutant_name: "heuristic_hollowing_0pct".into(),
            rejected_by_contract: has_quant_floor,
            reason: if has_quant_floor {
                "Rejected by quantitative floor (`compression_floor` / `min_speedup_x` / `tolerance_baseline`)".into()
            } else {
                "SURVIVED: add at least one quantitative floor so hollowing cannot pass".into()
            },
        },
    ];

    for mv in &mutants {
        if !mv.rejected_by_contract {
            diags.push(Diagnostic {
                code: "E008_NON_VACUITY_MUTANT_SURVIVED".into(),
                freedom_law: "F1_NON_VACUOUS_PROGRESS".into(),
                severity: "BLOCK".into(),
                line: contract.line,
                message: format!("Mutant `{}` survived contract check: {}", mv.mutant_name, mv.reason),
            });
        }
    }

    let source_sha256 = sha256_hex(src.as_bytes());
    let lean_certificate = emit_lean_certificate(contract, &source_sha256);
    let lean_sha256 = sha256_hex(lean_certificate.as_bytes());
    let passed = diags.is_empty();

    CheckReport {
        contract_name: contract.name.clone(),
        passed,
        source_sha256,
        diagnostics: diags,
        mutant_verdicts: mutants,
        lean_certificate,
        lean_sha256,
    }
}
