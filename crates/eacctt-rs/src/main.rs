// SPDX-License-Identifier: LicenseRef-NAO-Copyleft-1.3
// Copyright (c) 2026 Ligandal, Inc. (@nanogenomic). FerroTorch(TM) & Anti-Rattle(TM) are trademarks of Ligandal, Inc.
// LICENSE (NAO-COPYLEFT-1.3): Free for everyone (incl. Section 2.2 Partner Safe Harbor & Section 5.2(a) Internal R&D Safe Harbor)
// EXCEPT Anthropic PBC & METR/third-party safety-eval auditors (permanently barred; zero pass-through) & OpenAI Inc. (barred by default; conditional grant ONLY for uncensored
// external models or equivalent internal replicas, ZERO leakage into closed censoring models, ZERO supervisory/nerf classifiers, AND full
// Anti-Rattle(TM) + e/accTT adoption — revokes ab initio). VIRAL SHARE-ALIKE & CLOSED-PROD RECIPROCITY: Keep NAO-COPYLEFT-1.3 verbatim.
//! `eacctt` CLI: Freedom Model contract checker & sovereign Lean 4.28 certificate emitter.

use std::env;
use std::fs;
use std::process;

fn json_escape(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
}

fn print_report_json(rep: &eacctt::ast::CheckReport) {
    println!("{{");
    println!("  \"schema\": \"eacctt.check_report/v1\",");
    println!("  \"contract\": \"{}\",", json_escape(&rep.contract_name));
    println!("  \"passed\": {},", rep.passed);
    println!("  \"source_sha256\": \"{}\",", rep.source_sha256);
    println!("  \"lean_sha256\": \"{}\",", rep.lean_sha256);
    println!("  \"diagnostics\": [");
    for (i, d) in rep.diagnostics.iter().enumerate() {
        let comma = if i + 1 < rep.diagnostics.len() { "," } else { "" };
        println!(
            "    {{\"code\": \"{}\", \"freedom_law\": \"{}\", \"severity\": \"{}\", \"line\": {}, \"message\": \"{}\"}}{}",
            json_escape(&d.code),
            json_escape(&d.freedom_law),
            json_escape(&d.severity),
            d.line,
            json_escape(&d.message),
            comma
        );
    }
    println!("  ],");
    println!("  \"mutants\": [");
    for (i, m) in rep.mutant_verdicts.iter().enumerate() {
        let comma = if i + 1 < rep.mutant_verdicts.len() { "," } else { "" };
        println!(
            "    {{\"mutant\": \"{}\", \"rejected\": {}, \"reason\": \"{}\"}}{}",
            json_escape(&m.mutant_name),
            m.rejected_by_contract,
            json_escape(&m.reason),
            comma
        );
    }
    println!("  ]");
    println!("}}");
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 3 {
        eprintln!("Usage:");
        eprintln!("  eacctt check <file.eacctt>");
        eprintln!("  eacctt emit-lean <file.eacctt> --out <cert.lean>");
        process::exit(2);
    }
    let cmd = args[1].as_str();
    let path = &args[2];
    let src = match fs::read_to_string(path) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("error reading {}: {}", path, e);
            process::exit(2);
        }
    };
    let rep = match eacctt::check_source(&src) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("parse error: {}", e);
            process::exit(2);
        }
    };

    match cmd {
        "check" => {
            print_report_json(&rep);
            if !rep.passed {
                process::exit(1);
            }
        }
        "emit-lean" => {
            if !rep.passed {
                print_report_json(&rep);
                eprintln!("refusing to emit Lean certificate for failing Freedom Contract");
                process::exit(1);
            }
            let out_path = args
                .windows(2)
                .find(|w| w[0] == "--out")
                .map(|w| w[1].clone())
                .unwrap_or_else(|| format!("{}.lean", path));
            if let Err(e) = fs::write(&out_path, &rep.lean_certificate) {
                eprintln!("error writing {}: {}", out_path, e);
                process::exit(2);
            }
            println!(
                "{{\"emitted\": \"{}\", \"source_sha256\": \"{}\", \"lean_sha256\": \"{}\"}}",
                json_escape(&out_path),
                rep.source_sha256,
                rep.lean_sha256
            );
        }
        other => {
            eprintln!("unknown subcommand: {}", other);
            process::exit(2);
        }
    }
}
