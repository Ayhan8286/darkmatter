//! Test-only layout prototype for the v0.3 resource-model investigation.
//!
//! This module is deliberately not part of the public API or language pipeline.
//! It tests checked logical-slot layout independently of any v0.3 parser,
//! typed IR, verifier, or interpreter implementation.

use std::collections::VecDeque;

#[derive(Debug, Clone, PartialEq, Eq)]
enum TypeDef {
    I64,
    Bool,
    Record(Vec<usize>),
    Variant(Vec<Option<usize>>),
    Array { element: usize, length: usize },
}

#[derive(Debug, Clone, Copy)]
struct Limits {
    max_types: usize,
    max_edges: usize,
    max_depth: usize,
    max_slots_per_type: usize,
    max_total_aggregate_slots: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum LayoutError {
    TooManyTypes,
    TooManyEdges,
    InvalidTypeReference { owner: usize, target: usize },
    EmptyRecord { type_id: usize },
    EmptyVariant { type_id: usize },
    RecursiveLayout,
    DepthLimit { type_id: usize, actual: usize },
    TypeSizeLimit { type_id: usize, actual: usize },
    TotalLayoutLimit { actual: usize },
    ArithmeticOverflow,
}

fn layout_slots(types: &[TypeDef], limits: Limits) -> Result<Vec<usize>, LayoutError> {
    if types.len() > limits.max_types {
        return Err(LayoutError::TooManyTypes);
    }

    // Build reverse edges so dependencies can be resolved before their users.
    // Repeated field uses remain repeated edges and are decremented accordingly.
    let mut dependencies = Vec::with_capacity(types.len());
    let mut dependents = vec![Vec::new(); types.len()];
    let mut edge_count = 0usize;

    for (owner, definition) in types.iter().enumerate() {
        let deps: Vec<usize> = match definition {
            TypeDef::I64 | TypeDef::Bool => Vec::new(),
            TypeDef::Record(fields) => {
                if fields.is_empty() {
                    return Err(LayoutError::EmptyRecord { type_id: owner });
                }
                fields.clone()
            }
            TypeDef::Variant(cases) => {
                if cases.is_empty() {
                    return Err(LayoutError::EmptyVariant { type_id: owner });
                }
                cases.iter().flatten().copied().collect()
            }
            TypeDef::Array { element, .. } => vec![*element],
        };

        edge_count = edge_count
            .checked_add(deps.len())
            .ok_or(LayoutError::ArithmeticOverflow)?;
        if edge_count > limits.max_edges {
            return Err(LayoutError::TooManyEdges);
        }

        for &target in &deps {
            if target >= types.len() {
                return Err(LayoutError::InvalidTypeReference { owner, target });
            }
            dependents[target].push(owner);
        }
        dependencies.push(deps);
    }

    let mut unresolved: Vec<usize> = dependencies.iter().map(Vec::len).collect();
    let mut ready = VecDeque::new();
    for (type_id, count) in unresolved.iter().enumerate() {
        if *count == 0 {
            ready.push_back(type_id);
        }
    }

    let mut sizes = vec![None; types.len()];
    let mut depths = vec![0usize; types.len()];
    let mut processed = 0usize;

    while let Some(type_id) = ready.pop_front() {
        let child_sizes = dependencies[type_id]
            .iter()
            .map(|&child| sizes[child].expect("dependency must be laid out first"))
            .collect::<Vec<_>>();
        let child_depths = dependencies[type_id]
            .iter()
            .map(|&child| depths[child])
            .collect::<Vec<_>>();

        let size = match &types[type_id] {
            TypeDef::I64 | TypeDef::Bool => 1,
            TypeDef::Record(_) => child_sizes.iter().try_fold(0usize, |sum, size| {
                sum.checked_add(*size)
                    .ok_or(LayoutError::ArithmeticOverflow)
            })?,
            TypeDef::Variant(cases) => {
                let max_payload = cases
                    .iter()
                    .flatten()
                    .map(|&child| sizes[child].expect("dependency must be laid out first"))
                    .max()
                    .unwrap_or(0);
                1usize
                    .checked_add(max_payload)
                    .ok_or(LayoutError::ArithmeticOverflow)?
            }
            TypeDef::Array { length, .. } => child_sizes[0]
                .checked_mul(*length)
                .ok_or(LayoutError::ArithmeticOverflow)?,
        };

        let depth = if dependencies[type_id].is_empty() {
            match types[type_id] {
                TypeDef::I64 | TypeDef::Bool => 0,
                TypeDef::Variant(_) | TypeDef::Array { .. } | TypeDef::Record(_) => 1,
            }
        } else {
            child_depths
                .iter()
                .copied()
                .max()
                .unwrap_or(0)
                .checked_add(1)
                .ok_or(LayoutError::ArithmeticOverflow)?
        };

        if depth > limits.max_depth {
            return Err(LayoutError::DepthLimit {
                type_id,
                actual: depth,
            });
        }
        if size > limits.max_slots_per_type {
            return Err(LayoutError::TypeSizeLimit {
                type_id,
                actual: size,
            });
        }

        sizes[type_id] = Some(size);
        depths[type_id] = depth;
        processed += 1;

        for &parent in &dependents[type_id] {
            unresolved[parent] -= 1;
            if unresolved[parent] == 0 {
                ready.push_back(parent);
            }
        }
    }

    if processed != types.len() {
        return Err(LayoutError::RecursiveLayout);
    }

    let mut total_aggregate_slots = 0usize;
    for (type_id, definition) in types.iter().enumerate() {
        if matches!(
            definition,
            TypeDef::Record(_) | TypeDef::Variant(_) | TypeDef::Array { .. }
        ) {
            total_aggregate_slots = total_aggregate_slots
                .checked_add(sizes[type_id].expect("all types must be laid out"))
                .ok_or(LayoutError::ArithmeticOverflow)?;
        }
    }
    if total_aggregate_slots > limits.max_total_aggregate_slots {
        return Err(LayoutError::TotalLayoutLimit {
            actual: total_aggregate_slots,
        });
    }

    Ok(sizes.into_iter().map(Option::unwrap).collect())
}

fn test_limits() -> Limits {
    Limits {
        max_types: 32,
        max_edges: 64,
        max_depth: 8,
        max_slots_per_type: 128,
        max_total_aggregate_slots: 512,
    }
}

#[test]
fn computes_record_array_and_variant_layouts() {
    let types = vec![
        TypeDef::I64,                // 0: 1 slot
        TypeDef::Bool,               // 1: 1 slot
        TypeDef::Record(vec![0, 1]), // 2: 2 slots
        TypeDef::Array {
            element: 2,
            length: 3,
        }, // 3: 6 slots
        TypeDef::Variant(vec![None, Some(0), Some(2)]), // 4: 3 slots
    ];
    assert_eq!(layout_slots(&types, test_limits()), Ok(vec![1, 1, 2, 6, 3]));
}

#[test]
fn rejects_cycles_even_through_zero_length_arrays() {
    let types = vec![
        TypeDef::Record(vec![1]),
        TypeDef::Array {
            element: 0,
            length: 0,
        },
    ];
    assert_eq!(
        layout_slots(&types, test_limits()),
        Err(LayoutError::RecursiveLayout)
    );
}

#[test]
fn rejects_checked_array_size_overflow() {
    let types = vec![
        TypeDef::I64,
        TypeDef::Record(vec![0, 0]),
        TypeDef::Array {
            element: 1,
            length: usize::MAX,
        },
    ];
    assert_eq!(
        layout_slots(&types, test_limits()),
        Err(LayoutError::ArithmeticOverflow)
    );
}

#[test]
fn enforces_exact_per_type_slot_boundary() {
    let types = vec![
        TypeDef::I64,
        TypeDef::Array {
            element: 0,
            length: 8,
        },
    ];
    let mut limits = test_limits();
    limits.max_slots_per_type = 8;
    assert_eq!(layout_slots(&types, limits), Ok(vec![1, 8]));
    limits.max_slots_per_type = 7;
    assert_eq!(
        layout_slots(&types, limits),
        Err(LayoutError::TypeSizeLimit {
            type_id: 1,
            actual: 8,
        })
    );
}

#[test]
fn enforces_total_aggregate_layout_boundary() {
    let types = vec![
        TypeDef::I64,
        TypeDef::Array {
            element: 0,
            length: 4,
        },
        TypeDef::Array {
            element: 0,
            length: 4,
        },
    ];
    let mut limits = test_limits();
    limits.max_total_aggregate_slots = 8;
    assert_eq!(layout_slots(&types, limits), Ok(vec![1, 4, 4]));
    limits.max_total_aggregate_slots = 7;
    assert_eq!(
        layout_slots(&types, limits),
        Err(LayoutError::TotalLayoutLimit { actual: 8 })
    );
}

#[test]
fn zero_length_array_has_zero_slots_but_retains_type_dependency() {
    let types = vec![
        TypeDef::Bool,
        TypeDef::Array {
            element: 0,
            length: 0,
        },
    ];
    assert_eq!(layout_slots(&types, test_limits()), Ok(vec![1, 0]));
}

#[test]
fn rejects_invalid_references_and_excessive_depth() {
    let invalid = vec![TypeDef::Array {
        element: 4,
        length: 1,
    }];
    assert_eq!(
        layout_slots(&invalid, test_limits()),
        Err(LayoutError::InvalidTypeReference {
            owner: 0,
            target: 4,
        })
    );

    let nested = vec![
        TypeDef::I64,
        TypeDef::Array {
            element: 0,
            length: 1,
        },
        TypeDef::Array {
            element: 1,
            length: 1,
        },
    ];
    let mut limits = test_limits();
    limits.max_depth = 1;
    assert_eq!(
        layout_slots(&nested, limits),
        Err(LayoutError::DepthLimit {
            type_id: 2,
            actual: 2,
        })
    );
}
