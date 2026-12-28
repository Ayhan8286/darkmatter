//! Fresh-child-process memory-envelope probe for v0.3 resource research.
//!
//! This synthetic harness measures the host process envelope of controlled
//! storage shapes. It does not execute DM-LANG programs or either unit-test
//! prototype. Results are empirical host observations, never language limits.

use std::env;
use std::hint::black_box;
use std::process::{Command, ExitCode};

const SCENARIOS: [&str; 10] = ["W0", "W1", "W2", "W3", "W4", "W5", "W6", "W7", "W8", "W9"];
const DEFAULT_SCALE: usize = 4096;

#[derive(Clone, Copy)]
struct Shape {
    frames: usize,
    slots_per_frame: usize,
    scopes: usize,
    slots_per_scope: usize,
    copy_slots: usize,
    repetitions: usize,
    tasks: usize,
}

fn shape(id: &str) -> Option<Shape> {
    Some(match id {
        "W0" => Shape {\n            frames: 0,\n            slots_per_frame: 0,\n            scopes: 0,\n            slots_per_scope: 0,\n            copy_slots: 0,\n            repetitions: 0,\n            tasks: 0,\n        },
        "W1" => Shape {\n            frames: 4,\n            slots_per_frame: 2,\n            scopes: 0,\n            slots_per_scope: 0,\n            copy_slots: 0,\n            repetitions: 1,\n            tasks: 4,\n        },
        "W2" => Shape {\n            frames: 2,\n            slots_per_frame: 2,\n            scopes: 1,\n            slots_per_scope: 2,\n            copy_slots: 0,\n            repetitions: 1,\n            tasks: 4,\n        },
        "W3" => Shape {\n            frames: 1,\n            slots_per_frame: 1,\n            scopes: 3,\n            slots_per_scope: 1,\n            copy_slots: 0,\n            repetitions: 1,\n            tasks: 3,\n        },
        "W4" => Shape {\n            frames: 1,\n            slots_per_frame: 5,\n            scopes: 1,\n            slots_per_scope: 3,\n            copy_slots: 3,\n            repetitions: 1,\n            tasks: 3,\n        },
        "W5" => Shape {\n            frames: 2,\n            slots_per_frame: 2,\n            scopes: 0,\n            slots_per_scope: 0,\n            copy_slots: 1,\n            repetitions: 1,\n            tasks: 2,\n        },
        "W6" => Shape {\n            frames: 1,\n            slots_per_frame: 6,\n            scopes: 1,\n            slots_per_scope: 3,\n            copy_slots: 3,\n            repetitions: 8,\n            tasks: 8,\n        },
        "W7" => Shape {\n            frames: 4,\n            slots_per_frame: 1,\n            scopes: 0,\n            slots_per_scope: 0,\n            copy_slots: 0,\n            repetitions: 1,\n            tasks: 4,\n        },
        "W8" => Shape {\n            frames: 1,\n            slots_per_frame: 1,\n            scopes: 0,\n            slots_per_scope: 0,\n            copy_slots: 0,\n            repetitions: 1,\n            tasks: 1,\n        },
        "W9" => Shape {\n            frames: 0,\n            slots_per_frame: 0,\n            scopes: 2,\n            slots_per_scope: 2,\n            copy_slots: 0,\n            repetitions: 1,\n            tasks: 4,\n        },
        _ => return None,
    })
}

#[derive(Clone, Copy)]
struct MemorySample {
    rss_kib: Option<u64>,
    hwm_kib: Option<u64>,
}

#[cfg(target_os = "linux")]
fn memory_sample() -> MemorySample {
    let status = std::fs::read_to_string("/proc/self/status").ok();
    let parse = |key: &str| -> Option<u64> {
        status.as_ref()?.lines().find_map(|line| {
            let rest = line.strip_prefix(key)?;
            rest.split_whitespace().next()?.parse().ok()
        })
    };
    MemorySample {\n        rss_kib: parse("VmRSS:"),\n        hwm_kib: parse("VmHWM:"),\n    }
}

#[cfg(not(target_os = "linux"))]
fn memory_sample() -> MemorySample {
    MemorySample {\n        rss_kib: None,\n        hwm_kib: None,\n    }
}

fn allocate(count: usize) -> Result<Vec<u64>, String> {
    let mut values = Vec::new();
    values\n        .try_reserve_exact(count)\n        .map_err(|e| format!("allocation failed: {e}"))?;
    values.resize(count, 0xD4A7_4A7A_D4A7_4A7A);
    Ok(values)
}

fn child(model: &str, scenario: &str, scale: usize) -> Result<(), String> {
    let fixture = shape(scenario).ok_or_else(|| format!("unknown scenario: {scenario}"))?;
    if model != "multi" && model != "flat" {
        return Err(format!("unknown model: {model}"));
    }
    let baseline = memory_sample();
    let mut frame_buffers: Vec<Vec<u64>> = Vec::new();
    let mut temporary_buffers: Vec<Vec<u64>> = Vec::new();
    let mut flat_cells: Vec<u64> = Vec::new();
    let mut descriptors: Vec<usize> = Vec::new();
    let tasks;

    let frame_count = fixture.frames;
    let frame_slots = fixture.slots_per_frame.saturating_mul(scale);
    let scope_count = fixture.scopes;
    let scope_slots = fixture.slots_per_scope.saturating_mul(scale);
    let copy_count = fixture.copy_slots.saturating_mul(scale);
    let task_count = fixture.tasks.saturating_mul(scale);

    if model == "multi" {
        frame_buffers\n            .try_reserve_exact(frame_count)\n            .map_err(|e| e.to_string())?;
        for _ in 0..frame_count {
            frame_buffers.push(allocate(frame_slots)?);
        }
        temporary_buffers\n            .try_reserve_exact(scope_count)\n            .map_err(|e| e.to_string())?;
        for _ in 0..scope_count {
            temporary_buffers.push(allocate(scope_slots)?);
        }
    } else {
        let cells = frame_count.checked_mul(frame_slots)
            .and_then(|v| scope_count.checked_mul(scope_slots).and_then(|t| v.checked_add(t)))
            .ok_or_else(|| "cell count overflow".to_owned())?;
        flat_cells = allocate(cells)?;
        descriptors.try_reserve_exact(frame_count.saturating_add(scope_count))
            .map_err(|e| e.to_string())?;
        descriptors.resize(frame_count.saturating_add(scope_count), 0);
    }

    tasks = allocate(task_count)?;
    let mut scratch = if copy_count > 0 {\n        Some(allocate(copy_count)?)\n    } else {\n        None\n    };
    if let Some(values) = scratch.as_mut() {
        for iteration in 0..fixture.repetitions {
            let index = iteration % copy_count;
            values[index] = iteration as u64;
            black_box(&*values);
        }
    }
    black_box((\n        &frame_buffers,\n        &temporary_buffers,\n        &flat_cells,\n        &descriptors,\n        &tasks,\n        &scratch,\n    ));
    let peak = memory_sample();
    let storage_payload_bytes = (frame_buffers.iter().map(|v| v.capacity()).sum::<usize>()
        + temporary_buffers.iter().map(|v| v.capacity()).sum::<usize>()
        + flat_cells.capacity() + tasks.capacity() + scratch.as_ref().map_or(0, Vec::capacity))
        .checked_mul(std::mem::size_of::<u64>()).unwrap_or(usize::MAX)
        .saturating_add(descriptors.capacity().saturating_mul(std::mem::size_of::<usize>()))
        .saturating_add(frame_buffers.capacity().saturating_mul(std::mem::size_of::<Vec<u64>>()))
        .saturating_add(temporary_buffers.capacity().saturating_mul(std::mem::size_of::<Vec<u64>>()));

    // Keep allocations alive until after the peak sample, then let the child exit.
    println!(
        "{{\"kind\":\"sample\",\"scenario\":\"{scenario}\",\"model\":\"{model}\",\"scale\":{scale},\"baseline_rss_kib\":{},\"baseline_hwm_kib\":{},\"peak_rss_kib\":{},\"peak_hwm_kib\":{},\"logical_frame_count\":{frame_count},\"logical_frame_slots_each\":{frame_slots},\"logical_scope_count\":{scope_count},\"logical_scope_slots_each\":{scope_slots},\"task_entries\":{task_count},\"copy_slots\":{copy_count},\"repetitions\":{},\"storage_payload_bytes\":{}}}",
        opt(baseline.rss_kib),\n        opt(baseline.hwm_kib),\n        opt(peak.rss_kib),\n        opt(peak.hwm_kib),
        fixture.repetitions,
        storage_payload_bytes
    );
    Ok(())
}

fn opt(value: Option<u64>) -> String {
    value.map_or_else(|| "null".to_owned(), |v| v.to_string())
}

fn json_number(record: &str, key: &str) -> Option<u64> {
    let marker = format!("\"{key}\":");
    let value = record.split_once(&marker)?.1;
    let digits: String = value.chars().take_while(char::is_ascii_digit).collect();
    digits.parse().ok()
}

fn median(values: &mut [u64]) -> Option<f64> {
    if values.is_empty() {
        return None;
    }
    values.sort_unstable();
    let middle = values.len() / 2;
    Some(if values.len() % 2 == 0 {
        (values[middle - 1] as f64 + values[middle] as f64) / 2.0
    } else {
        values[middle] as f64
    })
}

fn run_parent(repetitions: usize, scale: usize, smoke: bool) -> Result<(), String> {
    let current = env::current_exe().map_err(|e| e.to_string())?;
    let scenarios: &[&str] = if smoke { &["W1"] } else { &SCENARIOS };
    let models = ["multi", "flat"];
    let repeats = if smoke { 1 } else { repetitions };
    let rustc = Command::new("rustc")
        .arg("--version")
        .output()
        .ok()
        .map(|output| String::from_utf8_lossy(&output.stdout).trim().to_owned())
        .unwrap_or_else(|| "not-recorded".to_owned());
    println!(
        "{{\"kind\":\"environment\",\"os\":\"{}\",\"arch\":\"{}\",\"rustc\":\"{}\",\"allocator\":\"Rust default global allocator (platform-dependent)\",\"profile\":\"{}\",\"commit\":\"{}\",\"measurement\":\"Linux /proc/self/status VmRSS and VmHWM; null on unsupported OS\"}}",
        env::consts::OS,
        env::consts::ARCH,
        rustc,
        if cfg!(debug_assertions) { "debug" } else { "release" },
        env::var("GITHUB_SHA").unwrap_or_else(|_| "unknown".to_owned())
    );
    for scenario in scenarios {
        for model in models {
            let mut rss_samples = Vec::new();
            let mut hwm_samples = Vec::new();
            for repetition in 0..repeats {
                let output = Command::new(&current)
                    .args(["--child", model, scenario, &scale.to_string()])
                    .output()
                    .map_err(|e| e.to_string())?;
                if !output.status.success() {
                    return Err(format!(
                        "child {scenario}/{model} failed: {}",
                        String::from_utf8_lossy(&output.stderr)
                    ));
                }
                let line = String::from_utf8(output.stdout).map_err(|e| e.to_string())?;
                for record in line.lines() {
                    if let Some(value) = json_number(record, "peak_rss_kib") {
                        rss_samples.push(value);
                    }
                    if let Some(value) = json_number(record, "peak_hwm_kib") {
                        hwm_samples.push(value);
                    }
                    let raw = record.strip_suffix('}').unwrap_or(record);
                    println!("{raw},\"repetition\":{repetition}}}");
                }
            }
            let rss_median = median(&mut rss_samples);
            let hwm_median = median(&mut hwm_samples);
            let rss_max = rss_samples.iter().max().copied();
            let hwm_max = hwm_samples.iter().max().copied();
            println!(
                "{{\"kind\":\"summary\",\"scenario\":\"{scenario}\",\"model\":\"{model}\",\"repetitions\":{repeats},\"scale\":{scale},\"peak_rss_median_kib\":{},\"peak_rss_max_kib\":{},\"peak_hwm_median_kib\":{},\"peak_hwm_max_kib\":{}}}",
                rss_median.map_or_else(|| "null".to_owned(), |v| format!("{v:.1}")),
                opt(rss_max),
                hwm_median.map_or_else(|| "null".to_owned(), |v| format!("{v:.1}")),
                opt(hwm_max)
            );
        }
    }
    Ok(())
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let result = if args.first().map(String::as_str) == Some("--child") {
        if args.len() != 4 {
            Err("usage: --child <multi|flat> <W0..W9> <scale>".to_owned())
        } else {
            let scale = args[3].parse::<usize>().map_err(|e| e.to_string());
            scale.and_then(|scale| child(&args[1], &args[2], scale))
        }
    } else {
        let smoke = args.iter().any(|arg| arg == "--smoke");
        let repetitions = args.iter().position(|arg| arg == "--repetitions")
            .and_then(|i| args.get(i + 1)).and_then(|v| v.parse().ok()).unwrap_or(3);
        let scale = args.iter().position(|arg| arg == "--scale")
            .and_then(|i| args.get(i + 1)).and_then(|v| v.parse().ok()).unwrap_or(DEFAULT_SCALE);
        run_parent(repetitions, scale, smoke)
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("v03-memory-harness: {error}");
            ExitCode::FAILURE
        }
    }
}
