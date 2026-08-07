// Ternary Experiment Examples
// Run with: cargo run --example sweep

use ternary_experiment::{Params, run};

fn main() {
    // Example 1: Baseline — balanced population, moderate parameters
    println!("=== Example 1: Baseline (100 agents, 1000 ticks) ===\n");
    let params = Params::new(100, 1000);
    let result = run(params, 42);
    print_result("baseline", &result);

    // Example 2: High tunnel rate — agents escape apathy quickly
    println!("\n=== Example 2: High Tunnel Rate (0.05) ===\n");
    let params = Params::new(100, 1000).with_tunnel(0.05);
    let result = run(params, 42);
    print_result("high-tunnel", &result);

    // Example 3: High trap rate — agents fall into apathy quickly
    println!("\n=== Example 3: High Trap Rate (0.05) ===\n");
    let params = Params::new(100, 1000).with_trap(0.05);
    let result = run(params, 42);
    print_result("high-trap", &result);

    // Example 4: Low forgiveness — trust never rebuilds
    println!("\n=== Example 4: Low Forgiveness (0.1) ===\n");
    let params = Params::new(100, 1000).with_forgiveness(0.1);
    let result = run(params, 42);
    print_result("low-forgiveness", &result);

    // Example 5: High forgiveness — trust rebuilds fast
    println!("\n=== Example 5: High Forgiveness (0.9) ===\n");
    let params = Params::new(100, 1000).with_forgiveness(0.9);
    let result = run(params, 42);
    print_result("high-forgiveness", &result);

    // Example 6: Parameter sweep — tunnel rate vs survival
    println!("\n=== Example 6: Tunnel Rate Sweep ===\n");
    println!("  tunnel_rate | survival_rate | peak_survival | collapse_tick");
    println!("  ------------|---------------|---------------|-------------");
    for i in 0..10 {
        let tunnel = 0.001 + (i as f64) * 0.005;
        let params = Params::new(100, 1000).with_tunnel(tunnel);
        let result = run(params, 100 + i);
        println!("  {:>11.3} | {:>13.4} | {:>13.4} | {}",
            tunnel,
            result.survival_rate,
            result.peak_survival,
            result.tick_of_collapse.map(|t| t.to_string()).unwrap_or("none".to_string())
        );
    }

    // Example 7: Reproducibility — same seed, same result
    println!("\n=== Example 7: Reproducibility Check ===\n");
    let params = Params::new(50, 500);
    let r1 = run(params, 999);
    let r2 = run(params, 999);
    let r3 = run(params, 1000); // different seed
    println!("  seed=999 run 1: γ={:.4}, survival={:.4}", r1.final_gamma, r1.survival_rate);
    println!("  seed=999 run 2: γ={:.4}, survival={:.4}", r2.final_gamma, r2.survival_rate);
    println!("  seed=1000:      γ={:.4}, survival={:.4}", r3.final_gamma, r3.survival_rate);
    println!("  same seed matches: {}", (r1.final_gamma - r2.final_gamma).abs() < 1e-10);
}

fn print_result(label: &str, result: &ternary_experiment::Result) {
    println!("  [{label}]");
    println!("    γ (balance):       {:.4}", result.final_gamma);
    println!("    |γ| (polarization): {:.4}", result.final_abs_gamma);
    println!("    entropy:           {:.4}", result.final_entropy);
    println!("    survival rate:     {:.4}", result.survival_rate);
    println!("    peak survival:     {:.4}", result.peak_survival);
    println!("    mean dwell time:   {:.2}", result.mean_dwell);
    println!("    flip rate:         {:.4}", result.flip_rate);
    match result.tick_of_collapse {
        Some(t) => println!("    collapse tick:     {} (population collapsed)", t),
        None => println!("    collapse tick:     none (population survived)"),
    }
}
