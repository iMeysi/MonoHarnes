use monoai_core::harness::{load_local_folder_into_scope, run_harness_turn, HarnessProgress};
use monoai_core::models::{load_state_from_path, save_state_to_path, HarnessMode, ProviderKind};
use monoai_core::providers::detect_provider_from_key;
use std::io::{self, Write};
use std::path::PathBuf;

fn main() {
    let state_path = PathBuf::from("monoai_cli_state.json");
    let mut state = load_state_from_path(&state_path);
    if let Ok(cwd) = std::env::current_dir() {
        let _ = load_local_folder_into_scope(&mut state, &cwd);
    }

    println!("=== MonoAI Rust Harness CLI (Zero CORS · Native Speed) ===");
    println!("Commands: /key <API_KEY> | /provider <nvidia|google|openai|deepseek|bionic|ollama> | /model <ID> | /plan | /review | /agent | /quit");

    let stdin = io::stdin();
    loop {
        print!("\nmono [{} | {}]> ", state.settings.harness_mode.label(), state.settings.provider.display_name());
        let _ = io::stdout().flush();
        let mut line = String::new();
        if stdin.read_line(&mut line).is_err() || line.is_empty() {
            break;
        }
        let input = line.trim();
        if input.is_empty() {
            continue;
        }
        if input == "/quit" || input == "/exit" {
            break;
        }
        if let Some(k) = input.strip_prefix("/key ") {
            state.settings.api_key = k.trim().to_string();
            if let Some(det) = detect_provider_from_key(k) {
                state.settings.provider = det;
                state.settings.base_url = det.default_base_url().to_string();
            }
            let _ = save_state_to_path(&state_path, &state);
            println!("Saved key for {}", state.settings.provider.display_name());
            continue;
        }
        if let Some(p) = input.strip_prefix("/provider ") {
            let prov = ProviderKind::from_key_name(p);
            state.settings.provider = prov;
            state.settings.base_url = prov.default_base_url().to_string();
            let _ = save_state_to_path(&state_path, &state);
            println!("Provider set to {}", prov.display_name());
            continue;
        }
        if let Some(m) = input.strip_prefix("/model ") {
            state.settings.custom_model = m.trim().to_string();
            let _ = save_state_to_path(&state_path, &state);
            println!("Model set to {}", state.settings.custom_model);
            continue;
        }
        if input == "/agent" { state.settings.harness_mode = HarnessMode::Agent; println!("Mode: Agent"); continue; }
        if input == "/plan" { state.settings.harness_mode = HarnessMode::Plan; println!("Mode: Plan"); continue; }
        if input == "/review" { state.settings.harness_mode = HarnessMode::Review; println!("Mode: Review"); continue; }

        let res = run_harness_turn(
            &mut state,
            input,
            true,
            |call| {
                print!("Approve {} on {}? [y/N]: ", call.name, if !call.cmd.is_empty() { &call.cmd } else { &call.path });
                let _ = io::stdout().flush();
                let mut ans = String::new();
                let _ = io::stdin().read_line(&mut ans);
                ans.trim().eq_ignore_ascii_case("y")
            },
            |prog| match prog {
                HarnessProgress::StepStarted { step, max_steps } => println!("[step {}/{}]", step, max_steps),
                HarnessProgress::ToolExecuted(rec) => println!("  [{}] {} -> {}", rec.name, rec.target, rec.status_label),
                HarnessProgress::Completed(_) => {}
            },
        );
        let _ = save_state_to_path(&state_path, &state);
        match res {
            Ok(msg) => println!("\n{}", msg.content),
            Err(e) => eprintln!("\nError: {}", e),
        }
    }
}
