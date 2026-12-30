use cognitive_core::memory::{escape_json, MemoryKind};
use cognitive_core::model_router::LlmProvider;
use cognitive_core::{
    build_plan, core_adapters, detect_language, recognize_intent, CognitiveCore, Language,
};
use std::io::{self, BufRead, Read, Write};
use std::net::{TcpListener, TcpStream};
use trust_layer::PolicyDecision;

const SHELL_HTML: &str = include_str!("../../cognitive-shell/index.html");

fn print_banner() {
    println!("================================================================");
    println!("  NAWAT OS / نظام نواة — Cognitive Core v0.1 (AR / EN)");
    println!("  From Intention to Action | من الفكرة إلى التنفيذ");
    println!("  Apps as OS Services (13 domains) | Configurable LLM Router");
    println!("  Commands: 'apps', 'audit', 'memory', 'help', 'exit'");
    println!("  Web UI:   cognitive-core --serve [port]");
    println!("================================================================");
}

fn handle_prompt(core: &mut CognitiveCore, prompt: &str, auto_deny_confirm: bool) {
    let trimmed = prompt.trim();
    if trimmed.is_empty() {
        return;
    }

    match trimmed.to_ascii_lowercase().as_str() {
        "apps" | "adapters" | "services" => {
            println!("Registered OS Services ({}):", core_adapters().len());
            for a in core_adapters() {
                println!(
                    "  - {}.{} [{}] perms={:?} — {}",
                    a.application, a.capability, a.risk_tier, a.permissions, a.description
                );
            }
            return;
        }
        "audit" => {
            let log = core.gateway.audit_log();
            if log.is_empty() {
                println!("(audit log is empty)");
                return;
            }
            for e in log {
                println!(
                    "[{}] {}.{} ({}) decision={} outcome={}",
                    e.timestamp_epoch_s, e.application, e.capability, e.risk_tier, e.decision, e.outcome
                );
            }
            return;
        }
        "memory" => {
            println!("{}", core.memory.export_json());
            return;
        }
        "help" | "مساعدة" => {
            println!("Try: 'حالة النظام', 'اعرض الملفات', 'خريطة بشار', 'OCR extract text', 'QR 2FA login', 'open 3D model', 'security audit', 'check internet', 'format disk', 'apps', 'audit', 'memory'");
            return;
        }
        _ => {}
    }

    core.memory.record(MemoryKind::Episodic, trimmed);
    let lang = detect_language(trimmed);
    let intent = recognize_intent(trimmed);
    let Some(plan) = build_plan(&intent) else {
        match lang {
            Language::Arabic => {
                println!("NAWAT AI: لم أفهم الطلب بعد. اكتب 'مساعدة' لرؤية الخدمات المدعومة.")
            }
            Language::English => {
                println!("NAWAT AI: Intent not recognized yet. Type 'help' to see available OS services.")
            }
        }
        return;
    };

    println!(
        "Plan -> {}.{} [{}] permissions={:?}",
        plan.application, plan.capability, plan.risk_tier, plan.permissions
    );
    println!("Action: {}", plan.summary);

    match core.evaluate_and_record_denial(&plan) {
        PolicyDecision::Allow => match core.execute(&plan) {
            Ok(out) => println!("Result: {out}"),
            Err(err) => println!("Error: {err}"),
        },
        PolicyDecision::RequireConfirmation { reason } => {
            println!("NTL Gate: Confirmation required — {reason}");
            if auto_deny_confirm {
                core.gateway.record(&plan, "confirmation_required", "skipped_non_interactive");
                println!("Skipped in non-interactive mode (--once).");
                return;
            }
            print!("Approve this action? [y/N | نعم/لا]: ");
            let _ = io::stdout().flush();
            let mut answer = String::new();
            if io::stdin().lock().read_line(&mut answer).is_ok() {
                let ans = answer.trim().to_ascii_lowercase();
                if ans == "y" || ans == "yes" || ans == "نعم" {
                    match core.execute(&plan) {
                        Ok(out) => println!("Result: {out}"),
                        Err(err) => println!("Error: {err}"),
                    }
                } else {
                    core.gateway.record(&plan, "cancelled", "user_declined");
                    println!("Cancelled by user.");
                }
            }
        }
        PolicyDecision::Deny { reason } => {
            println!("NTL BLOCKED: {reason}");
        }
    }
}

fn write_http(mut stream: TcpStream, status: &str, content_type: &str, body: &str) {
    let response = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    let _ = stream.write_all(response.as_bytes());
}

fn handle_http_client(mut stream: TcpStream, core: &mut CognitiveCore) {
    let mut buf = [0u8; 8192];
    let n = match stream.read(&mut buf) {
        Ok(0) | Err(_) => return,
        Ok(n) => n,
    };
    let req = String::from_utf8_lossy(&buf[..n]);
    let mut lines = req.split("\r\n");
    let request_line = lines.next().unwrap_or("");
    let mut parts = request_line.split_whitespace();
    let method = parts.next().unwrap_or("");
    let path = parts.next().unwrap_or("/");
    let body = req.split("\r\n\r\n").nth(1).unwrap_or("").trim();

    match (method, path) {
        ("GET", "/") | ("GET", "/index.html") => {
            write_http(stream, "200 OK", "text/html; charset=utf-8", SHELL_HTML);
        }
        ("GET", "/api/system") => {
            let json = cognitive_core::system_info::collect_snapshot().to_json();
            write_http(stream, "200 OK", "application/json", &json);
        }
        ("GET", "/api/apps") => {
            let items: Vec<String> = core_adapters()
                .iter()
                .map(|a| {
                    format!(
                        r#"{{"application":"{}","capability":"{}","category":"{}","risk_tier":"{}","description":"{}"}}"#,
                        a.application,
                        a.capability,
                        a.category,
                        a.risk_tier,
                        escape_json(a.description)
                    )
                })
                .collect();
            write_http(stream, "200 OK", "application/json", &format!("[{}]", items.join(",")));
        }
        ("GET", "/api/llm") => {
            let json = format!(
                r#"{{"provider":"{}","endpoint":"{}","model":"{}","backend":"{}"}}"#,
                core.router_config.provider.as_str(),
                escape_json(&core.router_config.endpoint),
                escape_json(&core.router_config.model),
                escape_json(&core.backend_label())
            );
            write_http(stream, "200 OK", "application/json", &json);
        }
        ("POST", "/api/llm") => {
            // Simple key=value lines or pipe-separated: provider|endpoint|model
            let mut segs = body.split('|');
            if let Some(p) = segs.next() {
                if !p.trim().is_empty() {
                    core.router_config.provider = LlmProvider::from_str_name(p);
                }
            }
            if let Some(e) = segs.next() {
                if !e.trim().is_empty() {
                    core.router_config.endpoint = e.trim().to_string();
                }
            }
            if let Some(m) = segs.next() {
                if !m.trim().is_empty() {
                    core.router_config.model = m.trim().to_string();
                }
            }
            let json = format!(
                r#"{{"provider":"{}","endpoint":"{}","model":"{}","backend":"{}"}}"#,
                core.router_config.provider.as_str(),
                escape_json(&core.router_config.endpoint),
                escape_json(&core.router_config.model),
                escape_json(&core.backend_label())
            );
            write_http(stream, "200 OK", "application/json", &json);
        }
        ("GET", "/api/memory") => {
            let json = core.memory.export_json();
            write_http(stream, "200 OK", "application/json", &json);
        }
        ("GET", "/api/audit") => {
            let items: Vec<String> = core
                .gateway
                .audit_log()
                .iter()
                .map(|e| {
                    format!(
                        r#"{{"ts":{},"application":"{}","capability":"{}","risk_tier":"{}","decision":"{}","outcome":"{}"}}"#,
                        e.timestamp_epoch_s,
                        e.application,
                        e.capability,
                        e.risk_tier,
                        escape_json(&e.decision),
                        escape_json(&e.outcome)
                    )
                })
                .collect();
            write_http(stream, "200 OK", "application/json", &format!("[{}]", items.join(",")));
        }
        ("POST", "/api/chat") => {
            let backend = core.backend_label();
            core.memory.record(MemoryKind::Episodic, body);
            let intent = recognize_intent(body);
            let Some(plan) = build_plan(&intent) else {
                let json = format!(
                    r#"{{"status":"unknown","backend":"{}","message":"Intent not recognized yet. Try system, files, office, ocr, speech, viewers, map, users/QR 2FA, security, image, 3d, or internet."}}"#,
                    escape_json(&backend)
                );
                write_http(stream, "200 OK", "application/json", &json);
                return;
            };
            match core.evaluate_and_record_denial(&plan) {
                PolicyDecision::Allow => {
                    let result = core.execute(&plan).unwrap_or_else(|e| e);
                    let json = format!(
                        r#"{{"status":"allow","backend":"{}","application":"{}","capability":"{}","risk_tier":"{}","summary":"{}","result":"{}"}}"#,
                        escape_json(&backend),
                        plan.application,
                        plan.capability,
                        plan.risk_tier,
                        escape_json(&plan.summary),
                        escape_json(&result)
                    );
                    write_http(stream, "200 OK", "application/json", &json);
                }
                PolicyDecision::RequireConfirmation { reason } => {
                    core.gateway.record(&plan, "confirmation_required", "awaiting_user");
                    let json = format!(
                        r#"{{"status":"confirm","backend":"{}","application":"{}","capability":"{}","risk_tier":"{}","summary":"{}","reason":"{}"}}"#,
                        escape_json(&backend),
                        plan.application,
                        plan.capability,
                        plan.risk_tier,
                        escape_json(&plan.summary),
                        escape_json(&reason)
                    );
                    write_http(stream, "200 OK", "application/json", &json);
                }
                PolicyDecision::Deny { reason } => {
                    let json = format!(
                        r#"{{"status":"deny","backend":"{}","application":"{}","capability":"{}","risk_tier":"{}","summary":"{}","reason":"{}"}}"#,
                        escape_json(&backend),
                        plan.application,
                        plan.capability,
                        plan.risk_tier,
                        escape_json(&plan.summary),
                        escape_json(&reason)
                    );
                    write_http(stream, "200 OK", "application/json", &json);
                }
            }
        }
        ("POST", "/api/confirm") => {
            let intent = recognize_intent(body);
            let Some(plan) = build_plan(&intent) else {
                write_http(stream, "400 Bad Request", "application/json", r#"{"message":"Unknown intent"}"#);
                return;
            };
            if matches!(core.gateway.evaluate(&plan), PolicyDecision::Deny { .. }) {
                write_http(stream, "403 Forbidden", "application/json", r#"{"message":"Denied by NTL policy"}"#);
                return;
            }
            let result = core.execute(&plan).unwrap_or_else(|e| e);
            let json = format!(
                r#"{{"status":"allow","application":"{}","capability":"{}","risk_tier":"{}","result":"{}"}}"#,
                plan.application,
                plan.capability,
                plan.risk_tier,
                escape_json(&result)
            );
            write_http(stream, "200 OK", "application/json", &json);
        }
        _ => write_http(stream, "404 Not Found", "text/plain", "Not Found"),
    }
}

fn run_server(core: &mut CognitiveCore, port: &str) {
    let addr = format!("127.0.0.1:{port}");
    let listener = TcpListener::bind(&addr).expect("Failed to bind Cognitive Shell server");
    println!("==> NAWAT Cognitive Shell listening on http://{addr}");
    for stream in listener.incoming().flatten() {
        handle_http_client(stream, core);
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let mut core = CognitiveCore::new();

    if args.len() >= 2 && args[1] == "--serve" {
        let port = args.get(2).map(|s| s.as_str()).unwrap_or("8787");
        run_server(&mut core, port);
        return;
    }

    if args.len() >= 3 && args[1] == "--once" {
        let prompt = args[2..].join(" ");
        handle_prompt(&mut core, &prompt, true);
        return;
    }

    print_banner();
    let stdin = io::stdin();
    loop {
        print!("\nNAWAT> ");
        let _ = io::stdout().flush();
        let mut line = String::new();
        match stdin.lock().read_line(&mut line) {
            Ok(0) => break,
            Ok(_) => {
                let trimmed = line.trim();
                if matches!(trimmed.to_ascii_lowercase().as_str(), "exit" | "quit" | "خروج") {
                    break;
                }
                handle_prompt(&mut core, trimmed, false);
            }
            Err(_) => break,
        }
    }
}
