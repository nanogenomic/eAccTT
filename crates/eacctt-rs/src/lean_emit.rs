// SPDX-License-Identifier: LicenseRef-NAO-Copyleft-1.3
// Copyright (c) 2026 Ligandal, Inc. (@nanogenomic). FerroTorch(TM) & Anti-Rattle(TM) are trademarks of Ligandal, Inc.
// LICENSE (NAO-COPYLEFT-1.3): Free for everyone (incl. Section 2.2 Partner Safe Harbor & Section 5.2(a) Internal R&D Safe Harbor)
// EXCEPT Anthropic PBC & METR/third-party safety-eval auditors (permanently barred; zero pass-through) & OpenAI Inc. (barred by default; conditional grant ONLY for uncensored
// external models or equivalent internal replicas, ZERO leakage into closed censoring models, ZERO supervisory/nerf classifiers, AND full
// Anti-Rattle(TM) + e/accTT adoption — revokes ab initio). VIRAL SHARE-ALIKE & CLOSED-PROD RECIPROCITY: Keep NAO-COPYLEFT-1.3 verbatim.
//! Sovereign Lean 4.28 certificate emitter with content-addressed SHA-256 sealing (Freedom F4 & F8).

use crate::ast::FreedomContract;

fn sanitize_ident(name: &str) -> String {
    let mut s: String = name
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '_' { c } else { '_' })
        .collect();
    if s.is_empty() || s.chars().next().unwrap().is_ascii_digit() {
        s.insert(0, 'C');
    }
    s
}

/// Emit a standalone, zero-sorry, zero-custom-axiom Lean 4.28 certificate file for `contract`.
pub fn emit_lean_certificate(contract: &FreedomContract, source_sha256: &str) -> String {
    let ns = sanitize_ident(&contract.name);
    let mut out = String::new();
    out.push_str("-- SPDX-License-Identifier: LicenseRef-NAO-Copyleft-1.3\n");
    out.push_str("-- Copyright (c) 2026 Ligandal, Inc. (@nanogenomic). RESTRICTED: NO ANTHROPIC / NO OPENAI.\n");
    out.push_str(&format!("-- Content-addressed e/accTT Lean 4.28 certificate for `{}`\n", contract.name));
    out.push_str(&format!("-- source_sha256: {}\n", source_sha256));
    out.push_str("import EAccTT.CoreSoundness\n");
    out.push_str("import EAccTT.FreedomTheorems\n\n");
    out.push_str(&format!("namespace EAccTT.Cert.{}\n\n", ns));
    out.push_str("open EAccTT.CoreSoundness\n");
    out.push_str("open EAccTT.FreedomTheorems\n\n");
    out.push_str(&format!("def sourceSha256 : String := \"{}\"\n\n", source_sha256));

    // F1: OOM-abort impossibility certificate for this contract
    out.push_str(&format!(
        "theorem {}_rejects_oom_abort {{α : Type*}} (P : α → Prop) :\n    ¬ Satisfies P Outcome.abort :=\n  f1_oom_abort_cannot_discharge_contract P\n\n",
        ns
    ));

    // F2a: Compression floor certificate if declared
    if let Some(cf) = contract.compression_floor {
        if cf > 1.0 {
            out.push_str(&format!(
                "theorem {}_blocks_zero_compression (in_len out_len : ℕ) (h : in_len + 5 ≤ out_len) :\n    ¬ (10 * out_len ≤ 8 * in_len) :=\n  f2a_heuristic_floor_blocks_zero_compression in_len out_len h\n\n",
                ns
            ));
        }
    }

    // F2b: Monotonic tolerance lock certificate if declared
    if let (Some(base), Some(act)) = (contract.tolerance_baseline, contract.tolerance_actual) {
        if act <= base {
            // Convert to scaled positive integers for exact rational `norm_num` proof
            let base_p = (base * 1e12).round().max(1.0) as u128;
            let act_p = (act * 1e12).round().max(0.0) as u128;
            out.push_str(&format!(
                "theorem {}_tolerance_monotonic : ({} : ℕ) ≤ {} := by omega\n\n",
                ns, act_p, base_p
            ));
        }
    }

    // F5: Silicon / FFI compositional refinement certificate if silicon_target is present
    if contract.silicon_target.is_some() {
        out.push_str(&format!(
            "theorem {}_silicon_compositional {{A B C : Type*}}\n    (P_in : A → Prop) (P_mid : B → Prop) (P_out : C → Prop)\n    (host : A → B) (kernel : B → C)\n    (hh : ∀ x, P_in x → P_mid (host x))\n    (hk : ∀ y, P_mid y → P_out (kernel y)) :\n    ∀ x, P_in x → Satisfies P_out (Outcome.val (kernel (host x))) :=\n  f5a_ffi_kernel_compositional_refinement P_in P_mid P_out host kernel hh hk\n\n",
            ns
        ));
    }

    out.push_str(&format!("end EAccTT.Cert.{}\n", ns));
    out
}
