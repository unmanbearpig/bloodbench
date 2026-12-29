#![forbid(unsafe_code)]
#![allow(
    non_snake_case,
    non_camel_case_types,
    non_upper_case_globals,
    unused,
    unreachable_code,
    unused_parens,
    non_shorthand_field_patterns
)]
pub mod support;
use direct_regex::support::*;
use std::{
    cmp::Ordering,
    collections::{HashMap, HashSet},
};
use support::*;
type Bytes = Vec<u8>;
type TestError = Box<dyn std::error::Error>;
use scopeguard::defer;
#[cfg(test)]
#[global_allocator]
static HEAP: &stats_alloc::StatsAlloc<std::alloc::System> = &stats_alloc::INSTRUMENTED_SYSTEM;
#[cfg(test)]
fn std_perf_heap_allocs() -> usize {
    HEAP.stats().allocations
}
#[cfg(test)]
include!("bulk_tests.rs");
#[cfg(test)]
include!("ignore_leaf_tests.rs");
#[cfg(test)]
include!("walk_tests.rs");
include!("darwin_bulk.rs");
include!("glob/class.rs");
include!("glob/match.rs");
include!("glob.rs");
include!("ignore/eval.rs");
include!("ignore/index.rs");
include!("ignore/parse.rs");
include!("ignore.rs");
include!("par_walk.rs");
include!("raw_walk.rs");
include!("walk/paths.rs");
include!("walk.rs");
