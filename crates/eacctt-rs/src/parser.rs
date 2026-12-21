// SPDX-License-Identifier: LicenseRef-NAO-Copyleft-1.3
// Copyright (c) 2026 Ligandal, Inc. (@nanogenomic). FerroTorch(TM) & Anti-Rattle(TM) are trademarks of Ligandal, Inc.
// LICENSE (NAO-COPYLEFT-1.3): Free for everyone (incl. Section 2.2 Partner Safe Harbor & Section 5.2(a) Internal R&D Safe Harbor)
// EXCEPT Anthropic PBC & METR/third-party safety-eval auditors (permanently barred; zero pass-through) & OpenAI Inc. (barred by default; conditional grant ONLY for uncensored
// external models or equivalent internal replicas, ZERO leakage into closed censoring models, ZERO supervisory/nerf classifiers, AND full
// Anti-Rattle(TM) + e/accTT adoption — revokes ab initio). VIRAL SHARE-ALIKE & CLOSED-PROD RECIPROCITY: Keep NAO-COPYLEFT-1.3 verbatim.
//! Human-auditable line-structured parser for `.eacctt` Freedom Model contracts.

use crate::ast::FreedomContract;

pub fn parse_contract(src: &str) -> Result<FreedomContract, String> {
    let mut name = String::new();
    let mut contract_line = 1usize;
    let mut proved = true;
    let mut allow_abort = false;
    let mut silicon_target = None;
    let mut precision_guard = None;
    let mut max_stack_ratio = None;
    let mut compression_floor = None;
    let mut tolerance_baseline = None;
    let mut tolerance_actual = None;
    let mut min_speedup_x = None;
    let mut const_scope = Vec::new();
    let mut patterns = Vec::new();
    let mut ensures = Vec::new();
    let mut body_lines = Vec::new();
    let mut in_body = false;

    for (idx, raw_line) in src.lines().enumerate() {
        let lineno = idx + 1;
        let trimmed = raw_line.trim();
        if trimmed.is_empty() || trimmed.starts_with("//") || trimmed.starts_with('#') {
            continue;
        }
        if in_body {
            if trimmed == "}" {
                in_body = false;
            } else {
                body_lines.push((lineno, trimmed.to_string()));
            }
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix("freedom_contract ") {
            name = rest.trim_end_matches('{').trim().to_string();
            contract_line = lineno;
        } else if trimmed == "body {" {
            in_body = true;
        } else if trimmed == "}" {
            continue;
        } else if let Some(rest) = trimmed.strip_prefix("const ") {
            let cname = rest.split('=').next().unwrap_or("").trim();
            if !cname.is_empty() {
                const_scope.push(cname.to_string());
            }
        } else if let Some(rest) = trimmed.strip_prefix("proved:") {
            proved = rest.trim().eq_ignore_ascii_case("true");
        } else if let Some(rest) = trimmed.strip_prefix("allow_abort:") {
            allow_abort = rest.trim().eq_ignore_ascii_case("true");
        } else if let Some(rest) = trimmed.strip_prefix("silicon_target:") {
            silicon_target = Some(rest.trim().to_string());
        } else if let Some(rest) = trimmed.strip_prefix("precision_guard:") {
            precision_guard = Some(rest.trim().to_string());
        } else if let Some(rest) = trimmed.strip_prefix("max_stack_ratio:") {
            max_stack_ratio = rest.trim().parse::<f64>().ok();
        } else if let Some(rest) = trimmed.strip_prefix("compression_floor:") {
            compression_floor = rest.trim().parse::<f64>().ok();
        } else if let Some(rest) = trimmed.strip_prefix("tolerance_baseline:") {
            tolerance_baseline = rest.trim().parse::<f64>().ok();
        } else if let Some(rest) = trimmed.strip_prefix("tolerance_actual:") {
            tolerance_actual = rest.trim().parse::<f64>().ok();
        } else if let Some(rest) = trimmed.strip_prefix("min_speedup_x:") {
            min_speedup_x = rest.trim().parse::<f64>().ok();
        } else if let Some(rest) = trimmed.strip_prefix("pattern:") {
            patterns.push((lineno, rest.trim().to_string()));
        } else if let Some(rest) = trimmed.strip_prefix("ensures:") {
            ensures.push((lineno, rest.trim().to_string()));
        } else {
            return Err(format!("line {}: unexpected directive `{}`", lineno, trimmed));
        }
    }

    if name.is_empty() {
        return Err("missing `freedom_contract <Name> { ... }` declaration".to_string());
    }

    Ok(FreedomContract {
        name,
        line: contract_line,
        proved,
        allow_abort,
        silicon_target,
        precision_guard,
        max_stack_ratio,
        compression_floor,
        tolerance_baseline,
        tolerance_actual,
        min_speedup_x,
        const_scope,
        patterns,
        ensures,
        body_lines,
    })
}
