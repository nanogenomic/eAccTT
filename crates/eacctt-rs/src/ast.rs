// SPDX-License-Identifier: LicenseRef-NAO-Copyleft-1.3
// Copyright (c) 2026 Ligandal, Inc. (@nanogenomic). FerroTorch(TM) & Anti-Rattle(TM) are trademarks of Ligandal, Inc.
// LICENSE (NAO-COPYLEFT-1.3): Free for everyone (incl. Section 2.2 Partner Safe Harbor & Section 5.2(a) Internal R&D Safe Harbor)
// EXCEPT Anthropic PBC & METR/third-party safety-eval auditors (permanently barred; zero pass-through) & OpenAI Inc. (barred by default; conditional grant ONLY for uncensored
// external models or equivalent internal replicas, ZERO leakage into closed censoring models, ZERO supervisory/nerf classifiers, AND full
// Anti-Rattle(TM) + e/accTT adoption — revokes ab initio). VIRAL SHARE-ALIKE & CLOSED-PROD RECIPROCITY: Keep NAO-COPYLEFT-1.3 verbatim.
//! Abstract syntax tree for `.eacctt` Accelerationist Type Theory contracts.

#[derive(Debug, Clone, PartialEq)]
pub struct FreedomContract {
    pub name: String,
    pub line: usize,
    pub proved: bool,
    pub allow_abort: bool,
    pub silicon_target: Option<String>,
    pub precision_guard: Option<String>,
    pub max_stack_ratio: Option<f64>,
    pub compression_floor: Option<f64>,
    pub tolerance_baseline: Option<f64>,
    pub tolerance_actual: Option<f64>,
    pub min_speedup_x: Option<f64>,
    pub const_scope: Vec<String>,
    pub patterns: Vec<(usize, String)>,
    pub ensures: Vec<(usize, String)>,
    pub body_lines: Vec<(usize, String)>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Diagnostic {
    pub code: String,
    pub freedom_law: String,
    pub severity: String,
    pub line: usize,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct MutantVerdict {
    pub mutant_name: String,
    pub rejected_by_contract: bool,
    pub reason: String,
}

#[derive(Debug, Clone)]
pub struct CheckReport {
    pub contract_name: String,
    pub passed: bool,
    pub source_sha256: String,
    pub diagnostics: Vec<Diagnostic>,
    pub mutant_verdicts: Vec<MutantVerdict>,
    pub lean_certificate: String,
    pub lean_sha256: String,
}
