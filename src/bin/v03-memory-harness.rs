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
        "W0" => Shape {
            frames: 0,
            slots_per_frame: 0,
            scopes: 0,
            slots_per_scope: 0,
            copy_slots: 0,
            repetitions: 0,
            tasks: 0,
        },
        "W1" => Shape {
            frames: 4,
            slots_per_frame: 2,
            scopes: 0,
            slots_per_scope: 0,
            copy_slots: 0,
            repetitions: 1,
            tasks: 4,
        },
        "W2" => Shape {
            frames: 2,
            slots_per_frame: 2,
            scopes: 1,
            slots_per_scope: 2,
            copy_slots: 0,
            repetitions: 1,
            tasks: 4,
        },
        "W3" => Shape {
            frames: 1,
            slots_per_frame: 1,
            scopes: 3,
            slots_per_scope: 1,
            copy_slots: 0,
            repetitions: 1,
            tasks: 3,
        },
        "W4" => Shape {
            frames: 1,
            slots_per_frame: 5,
            scopes: 1,
            slots_per_scope: 3,
            copy_slots: 3,
            repetitions: 1,
            tasks: 3,
        },
        "W5" => Shape {
            frames: 2,
            slots_per_frame: 2,
            scopes: 0,
            slots_per_scope: 0,
            copy_slots: 1,
            repetitions: 1,
            tasks: 2,
        },
        "W6" => Shape {
            frames: 1,
            slots_per_frame: 6,
            scopes: 1,
            slots_per_scope: 3,
            copy_slots: 3,
            repetitions: 8,
            tasks: 8,
        },
        "W7" => Shape {
            frames: 4,
            slots_per_frame: 1,
            scopes: 0,
            slots_per_scope: 0,
            copy_slots: 0,
            repetitions: 1,
            tasks: 4,
        },
        "W8" => Shape {
            frames: 1,
            slots_per_frame: 1,
            scopes: 0,
            slots_per_scope: 0,
            copy_slots: 0,
            repetitions: 1,
            tasks: 1,
        },
        "W9" => Shape {
            frames: 0,
            slots_per_frame: 0,
            scopes: 2,
            slots_per_scope: 2,
            copy_slots: 0,
            repetitions: 1,
            tasks: 4,
        },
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
    MemorySample {
        rss_kib: parse("VmRSS:"),
        hwm_kib: parse("VmHWM:"),
    }
}

#[cfg(not(target_os = "linux"))]
fn memory_sample() -> MemorySample {
    MemorySample {
        rss_kib: None,
        hwm_kib: None,
    }
}

fn allocate(count: usize) -> Result<Vec<u64>, String> {
    let mut values = Vec::new();
    values
        .try_reserve_exact(count)
        .map_err(|e| format!("allocation failed: {e}"))?;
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

    let frame_count = fixture.frames;
    let frame_slots = fixture.slots_per_frame.saturating_mul(scale);
    let scope_count = fixture.scopes;
    let scope_slots = fixture.slots_per_scope.saturating_mul(scale);
    let copy_count = fixture.copy_slots.saturating_mul(scale);
    let task_count = fixture.tasks.saturating_mul(scale);

    if model == "multi" {
        frame_buffers
            .try_reserve_exact(frame_count)
            .map_err(|e| e.to_string())?;
        for _ in 0..frame_count {
            frame_buffers.push(allocate(frame_slots)?);
        }
        temporary_buffers
            .try_reserve_exact(scope_count)
            .map_err(|e| e.to_string())?;
        for _ in 0..scope_count {
            temporary_buffers.push(allocate(scope_slots)?);
        }
    } else {
        let cells = frame_count
            .checked_mul(frame_slots)
            .and_then(|v| {
                scope_count
                    .checked_mul(scope_slots)
                    .and_then(|t| v.checked_add(t))
            })
            .ok_or_else(|| "cell count overflow".to_owned())?;
        flat_cells = allocate(cells)?;
        descriptors
            .try_reserve_exact(frame_count.saturating_add(scope_count))
            .map_err(|e| e.to_string())?;
        descriptors.resize(frame_count.saturating_add(scope_count), 0);
    }

    let tasks = allocate(task_count)?;
    let mut scratch = if copy_count > 0 {
        Some(allocate(copy_count)?)
    } else {
        None
    };
    if let Some(values) = scratch.as_mut() {
        for iteration in 0..fixture.repetitions {
            let index = iteration % copy_count;
            values[index] = iteration as u64;
            black_box(&*values);
        }
    }
    black_box((
        &frame_buffers,
        &temporary_buffers,
        &flat_cells,
        &descriptors,
        &tasks,
        &scratch,
    ));
    let peak = memory_sample();
    let cell_capacity_elements = frame_buffers
        .iter()
        .chain(temporary_buffers.iter())
        .fold(0_usize, |total, values| {
            total.saturating_add(values.capacity())
        })
        .saturating_add(flat_cells.capacity())
        .saturating_add(tasks.capacity())
        .saturating_add(scratch.as_ref().map_or(0, Vec::capacity));
    let descriptor_bytes = descriptors
        .capacity()
        .saturating_mul(std::mem::size_of::<usize>())
        .saturating_add(
            frame_buffers
                .capacity()
                .saturating_mul(std::mem::size_of::<Vec<u64>>()),
        )
        .saturating_add(
            temporary_buffers
                .capacity()
                .saturating_mul(std::mem::size_of::<Vec<u64>>()),
        );
    let storage_payload_bytes = cell_capacity_elements
        .saturating_mul(std::mem::size_of::<u64>())
        .saturating_add(descriptor_bytes);

    // Keep allocations alive until after the peak sample, then let the child exit.
    println!(
        "{{\"kind\":\"sample\",\"scenario\":\"{scenario}\",\"model\":\"{model}\",\"scale\":{scale},\"baseline_rss_kib\":{},\"baseline_hwm_kib\":{},\"peak_rss_kib\":{},\"peak_hwm_kib\":{},\"logical_frame_count\":{frame_count},\"logical_frame_slots_each\":{frame_slots},\"logical_scope_count\":{scope_count},\"logical_scope_slots_each\":{scope_slots},\"task_entries\":{task_count},\"copy_slots\":{copy_count},\"repetitions\":{},\"storage_payload_bytes\":{}}}",
        opt(baseline.rss_kib),
        opt(baseline.hwm_kib),
        opt(peak.rss_kib),
        opt(peak.hwm_kib),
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
        if cfg!(debug_assertions) {
            "debug"
        } else {
            "release"
        },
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
        let repetitions = args
            .iter()
            .position(|arg| arg == "--repetitions")
            .and_then(|i| args.get(i + 1))
            .and_then(|v| v.parse().ok())
            .unwrap_or(3);
        let scale = args
            .iter()
            .position(|arg| arg == "--scale")
            .and_then(|i| args.get(i + 1))
            .and_then(|v| v.parse().ok())
            .unwrap_or(DEFAULT_SCALE);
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
