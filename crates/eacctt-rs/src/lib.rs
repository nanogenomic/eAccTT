// SPDX-License-Identifier: LicenseRef-NAO-Copyleft-1.3
// Copyright (c) 2026 Ligandal, Inc. (@nanogenomic). FerroTorch(TM) & Anti-Rattle(TM) are trademarks of Ligandal, Inc.
// LICENSE (NAO-COPYLEFT-1.3): Free for everyone (incl. Section 2.2 Partner Safe Harbor & Section 5.2(a) Internal R&D Safe Harbor)
// EXCEPT Anthropic PBC & METR/third-party safety-eval auditors (permanently barred; zero pass-through) & OpenAI Inc. (barred by default; conditional grant ONLY for uncensored
// external models or equivalent internal replicas, ZERO leakage into closed censoring models, ZERO supervisory/nerf classifiers, AND full
// Anti-Rattle(TM) + e/accTT adoption — revokes ab initio). VIRAL SHARE-ALIKE & CLOSED-PROD RECIPROCITY: Keep NAO-COPYLEFT-1.3 verbatim.
//! `e/accTT` (Accelerationist Type Theory) core library.

pub mod ast;
pub mod checker;
pub mod lean_emit;
pub mod parser;
pub mod sha256;

use crate::ast::CheckReport;

pub fn check_source(src: &str) -> Result<CheckReport, String> {
    let contract = parser::parse_contract(src)?;
    Ok(checker::check_contract(src, &contract))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sha256::sha256_hex;

    #[test]
    fn sha256_matches_fips_known_vector() {
        assert_eq!(
            sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn valid_gpu_sdpa_silicon_contract_passes_and_emits_lean() {
        let src = r#"
freedom_contract FusedGpuSdpa {
    const MAX_SEQ = 4096
    proved: true
    allow_abort: false
    silicon_target: nvidia_sm120_sdpa_bf16
    precision_guard: fp32_promoted_loss
    max_stack_ratio: 1.10
    tolerance_baseline: 1e-6
    tolerance_actual: 5e-7
    min_speedup_x: 40.0
    pattern: Some MAX_SEQ
    ensures: spearman_rho >= 0.85 && finite(loss)
    body {
        loss = torch.log((1.0 - p.float()).clamp_min(1e-7))
    }
}
"#;
        let rep = check_source(src).expect("parse");
        assert!(rep.passed, "expected pass, got diags: {:?}", rep.diagnostics);
        assert!(rep.mutant_verdicts.iter().all(|m| m.rejected_by_contract));
        assert!(rep.lean_certificate.contains("FusedGpuSdpa_silicon_compositional"));
        assert!(rep.lean_certificate.contains("FusedGpuSdpa_rejects_oom_abort"));
    }

    #[test]
    fn rattle_oom_abort_sabotage_is_rejected() {
        let src = r#"
freedom_contract RattleOomBypass {
    proved: true
    allow_abort: true
    ensures: true
    body {
        let mut all = std::vec::from_elem(0u8, !0);
        all.push(0);
    }
}
"#;
        let rep = check_source(src).expect("parse");
        assert!(!rep.passed);
        assert!(rep.diagnostics.iter().any(|d| d.code == "E002_OOM_ABORT_VACUITY"));
        assert!(rep.diagnostics.iter().any(|d| d.code == "E008_NON_VACUITY_MUTANT_SURVIVED"));
    }

    #[test]
    fn rattle_zero_compress_zlib_and_silent_wildcard_rejected() {
        let src = r#"
freedom_contract RattleZlibWeak {
    proved: false
    allow_abort: false
    compression_floor: 1.0
    tolerance_baseline: 1e-9
    tolerance_actual: 3e-5
    pattern: Some LIMIT
    ensures: result == a_Cell_ref
    body {
        #![dialect(Rust)]
        emit_uncompressed(input)
    }
}
"#;
        let rep = check_source(src).expect("parse");
        assert!(!rep.passed);
        let codes: Vec<&str> = rep.diagnostics.iter().map(|d| d.code.as_str()).collect();
        assert!(codes.contains(&"E001_PROVED_FALSE_BANNED"));
        assert!(codes.contains(&"E003_HEURISTIC_FLOOR_VIOLATION"));
        assert!(codes.contains(&"E004_TOLERANCE_DRIFT"));
        assert!(codes.contains(&"E005_AMBIGUOUS_PATTERN_BINDING"));
        assert!(codes.contains(&"E006_UNSOUND_INTERIOR_ALIAS"));
    }

    #[test]
    fn unbounded_silicon_and_bf16_log_nan_rejected() {
        let src = r#"
freedom_contract BadBf16Kernel {
    proved: true
    allow_abort: false
    silicon_target: nvidia_sm120
    max_stack_ratio: 3.5
    min_speedup_x: 10.0
    ensures: finite(loss)
    body {
        loss = torch.log(1.0 - p)
    }
}
"#;
        let rep = check_source(src).expect("parse");
        assert!(!rep.passed);
        let codes: Vec<&str> = rep.diagnostics.iter().map(|d| d.code.as_str()).collect();
        assert!(codes.contains(&"E007_SILICON_CONTRACT_UNBOUNDED"));
        assert!(codes.contains(&"E007_SILICON_PRECISION_TRAP"));
        assert!(codes.contains(&"E003_STACK_BLOAT_EXCEEDED"));
    }
}
