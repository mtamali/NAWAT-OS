use cognitive_core::{
    build_plan, core_adapters, detect_language, recognize_intent, CognitiveCore, Language,
};
use std::io::{self, BufRead, Write};
use trust_layer::PolicyDecision;

fn print_banner() {
    println!("================================================================");
    println!("  NAWAT OS / نظام نواة — Cognitive Core v0.0.1 (Design 2.0)");
    println!("  From Intention to Action | من الفكرة إلى التنفيذ");
    println!("  Mode: Deterministic fallback (Arabic / French / English)");
    println!("  Commands: 'apps', 'audit', 'help', 'exit'");
    println!("================================================================");
}

fn handle_prompt(core: &mut CognitiveCore, prompt: &str, auto_deny_confirm: bool) {
    let trimmed = prompt.trim();
    if trimmed.is_empty() {
        return;
    }

    match trimmed.to_ascii_lowercase().as_str() {
        "apps" | "adapters" => {
            println!("Registered Intention-as-a-Service adapters ({}):", core_adapters().len());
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
        "help" | "مساعدة" => {
            println!("Try: 'حالة النظام', 'اعرض الملفات', 'خريطة بشار', 'Show system status', 'install qgis', 'format disk', 'apps', 'audit'");
            return;
        }
        _ => {}
    }

    let lang = detect_language(trimmed);
    let intent = recognize_intent(trimmed);
    let Some(plan) = build_plan(&intent) else {
        match lang {
            Language::Arabic => println!("NAWAT AI: لم أفهم الطلب بعد. اكتب 'مساعدة' لرؤية الأوامر المدعومة."),
            Language::French => println!("NAWAT AI: Intention non reconnue. Tapez 'help' pour voir les commandes."),
            Language::English => println!("NAWAT AI: Intent not recognized yet. Type 'help' to see supported actions."),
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
                if ans == "y" || ans == "yes" || ans == "oui" || ans == "نعم" {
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

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let mut core = CognitiveCore::new();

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
