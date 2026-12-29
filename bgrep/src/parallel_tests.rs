// Ported from apps/bgrep/parallel_tests.blood (Blood 0.0.19, MIT, Anomaly).
// apps/bgrep/parallel_tests.blood:17
#[derive(Clone, Debug, PartialEq, Copy, Eq, Hash, Ord, PartialOrd)]
pub enum WorkerPhase {
    Idle,
    ParkedReorder,
    ParkedHoldFd,
    WaitFd { unit: u8, reserved: u8 },
    ExecUnit { unit: u8, reserved: u8 },
    Flushing { chunk_cost: u8 },
    Exited,
}

// apps/bgrep/parallel_tests.blood:40
#[derive(Clone, Debug, PartialEq, Copy, Eq, Hash)]
pub struct ParState {
    pub w0: WorkerPhase,
    pub w1: WorkerPhase,
    pub sort_paths: bool,
    pub fd_avail: u8,
    pub fd_in_flight: u8,
    pub fd_waiters: u8,
    pub fd_wake_tokens: u8,
    pub stack_bits: u16,
    pub stack_len: u8,
    pub dir1_listed: bool,
    pub dir1_err_pending: bool,
    pub batch_ready_mask: u8,
    pub frontier_step: u8,
    pub buffered_cost: u8,
    pub in_flight_reserved: u8,
    pub coalesce_cost: u8,
    pub coalesce_errs: u8,
    pub flushing: bool,
    pub pending_units: u8,
    pub parked_waiters: u8,
    pub wake_tokens: u8,
    pub wake_closed: bool,
    pub had_error: bool,
    pub emitted_count: u8,
    pub order_violated: bool,
    pub epipe: bool,
}

// apps/bgrep/parallel_tests.blood:71
#[derive(Clone, Debug, PartialEq, Copy)]
pub enum ParAct {
    WorkerPop { w: u8 },
    WorkerRecvWake { w: u8 },
    WorkerAcquireFd { w: u8 },
    WorkerExecComplete { w: u8 },
    WorkerFlushStep { w: u8 },
    WorkerFlushEpipe { w: u8 },
    IdleDone,
}

// apps/bgrep/parallel_tests.blood:82
#[derive(Clone, Debug, PartialEq, Copy)]
pub enum ParFault {
    None,
    FlushBytesZero,
    SortNoneDropWalkErrors,
    SortNoneUnboundedPipe,
    GateExactFrontierOnHardCap,
    HoldFdAcrossReorderWait,
    DropWakeTokenOnSteal,
    EpipeForgetWakeClose,
}

// apps/bgrep/parallel_tests.blood:94
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct BgrepParSpec {
    pub sort_mode: Option<bool>,
    pub fault: ParFault,
    pub allow_epipe: bool,
}

// apps/bgrep/parallel_tests.blood:100
pub const SPEC_SOFT_CAP: u8 = 2;

// apps/bgrep/parallel_tests.blood:101
pub const SPEC_HARD_CAP: u8 = 2;

// apps/bgrep/parallel_tests.blood:102
pub const SPEC_FLUSH_BYTES: u8 = 1;

// apps/bgrep/parallel_tests.blood:103
pub const SPEC_MAX_COALESCE: u8 = 2;

// apps/bgrep/parallel_tests.blood:106
#[inline]
pub fn unit_cost(mut u: u8) -> u8 {
    if (u >= 1) && (u <= 4) { 1 } else { 0 }
}

// apps/bgrep/parallel_tests.blood:111
#[inline]
pub fn stack_get(mut bits: u16, mut idx: u8) -> u8 {
    ((((bits >> ((idx * 3u8) as u16)) & 7u16) as u8) - 1u8)
}

// apps/bgrep/parallel_tests.blood:116
#[inline]
pub fn stack_push(mut bits: u16, mut len: u8, mut u: u8) -> (u16, u8) {
    let mut shift: u16 = ((len * 3u8) as u16);
    let mut next_bits: u16 = ((bits & !(7u16 << shift)) | ((((u + 1u8) as u16) & 7u16) << shift));
    (next_bits, (len + 1u8))
}

// apps/bgrep/parallel_tests.blood:122
pub fn stack_swap_pop(mut bits: u16, mut len: u8, mut idx: u8) -> (u16, u8, u8) {
    let mut picked: u8 = stack_get(bits, idx);
    let mut last_idx: u8 = (len - 1u8);
    let mut top_u: u8 = stack_get(bits, last_idx);
    let mut top_mask: u16 = !(7u16 << ((last_idx * 3u8) as u16));
    let mut next_bits: u16 = (bits & top_mask);
    if (idx < last_idx) {
        let mut idx_shift: u16 = ((idx * 3u8) as u16);
        next_bits =
            ((next_bits & !(7u16 << idx_shift)) | ((((top_u + 1u8) as u16) & 7u16) << idx_shift));
    };
    (next_bits, last_idx, picked)
}

// apps/bgrep/parallel_tests.blood:136
#[inline]
pub fn get_worker(mut s: ParState, mut w: u8) -> WorkerPhase {
    if (w == 0) { s.w0 } else { s.w1 }
}

// apps/bgrep/parallel_tests.blood:141
#[inline]
pub fn set_worker(mut s: ParState, mut w: u8, mut ph: WorkerPhase) -> ParState {
    if (w == 0) {
        ParState { w0: ph, ..s }
    } else {
        ParState { w1: ph, ..s }
    }
}

// apps/bgrep/parallel_tests.blood:146
#[inline]
pub fn active_flush_cost(mut s: ParState) -> u8 {
    let mut c0: u8 = match s.w0 {
        WorkerPhase::Flushing {
            chunk_cost: chunk_cost,
        } => chunk_cost,
        _ => 0,
    };
    let mut c1: u8 = match s.w1 {
        WorkerPhase::Flushing {
            chunk_cost: chunk_cost,
        } => chunk_cost,
        _ => 0,
    };
    (c0 + c1)
}

// apps/bgrep/parallel_tests.blood:153
#[inline]
pub fn live_spec_cost(mut s: ParState) -> u8 {
    ((s.buffered_cost + s.coalesce_cost) + active_flush_cost(s))
}

// apps/bgrep/parallel_tests.blood:158
#[inline]
pub fn is_exact_frontier_unit(mut s: ParState, mut u: u8) -> bool {
    ((s.frontier_step <= 4) && (u == s.frontier_step))
}

// apps/bgrep/parallel_tests.blood:162
pub fn spec_find_admissible(mut s: ParState, mut fault: ParFault) -> Option<(u8, bool)> {
    if (s.stack_len == 0) {
        return None;
    };
    let mut live: u8 = live_spec_cost(s);
    if !(s.sort_paths) {
        if !(matches!(fault, ParFault::SortNoneUnboundedPipe)) {
            if ((s.flushing || (live > 0)) || (s.in_flight_reserved > 0))
                && ((live + s.in_flight_reserved) >= SPEC_HARD_CAP)
            {
                return None;
            };
        };
        return Some(((s.stack_len - 1u8), false));
    };
    if ((live + s.in_flight_reserved) < SPEC_SOFT_CAP) {
        let mut top_idx: u8 = (s.stack_len - 1u8);
        let mut top_u: u8 = stack_get(s.stack_bits, top_idx);
        return Some((top_idx, is_exact_frontier_unit(s, top_u)));
    };
    if s.flushing && (live >= SPEC_HARD_CAP) {
        return None;
    };
    if (matches!(fault, ParFault::GateExactFrontierOnHardCap)) && (live >= SPEC_HARD_CAP) {
        return None;
    };
    let mut i: u8 = s.stack_len;
    while (i > 0) {
        i -= 1u8;
        let mut u: u8 = stack_get(s.stack_bits, i);
        if is_exact_frontier_unit(s, u) {
            return Some((i, true));
        };
    }
    if ((live + s.in_flight_reserved) < SPEC_HARD_CAP) {
        return Some(((s.stack_len - 1u8), false));
    };
    None
}

// apps/bgrep/parallel_tests.blood:199
pub fn spec_drain_frontier(mut in_s: ParState, mut fault: ParFault) -> ParState {
    if !(in_s.sort_paths) {
        return in_s;
    };
    let mut s: ParState = in_s;
    let mut max_coal: u8 = if let ParFault::FlushBytesZero = (fault) {
        0
    } else {
        SPEC_MAX_COALESCE
    };
    {
        loop {
            if (s.frontier_step == 0) {
                if !(s.dir1_listed) {
                    break;
                };
                if s.dir1_err_pending {
                    s.dir1_err_pending = false;
                    s.had_error = true;
                    s.coalesce_errs += 1u8;
                };
                s.frontier_step = 1u8;
                continue;
            };
            if (s.frontier_step >= 1u8) && (s.frontier_step <= 4u8) {
                let mut u: u8 = s.frontier_step;
                let mut bit: u8 = (1u8 << u);
                if ((s.batch_ready_mask & bit) == 0u8) {
                    break;
                };
                if (s.coalesce_cost >= max_coal) {
                    break;
                };
                let mut c: u8 = unit_cost(u);
                s.batch_ready_mask = (s.batch_ready_mask & !(bit));
                if (s.buffered_cost >= c) {
                    s.buffered_cost -= c;
                } else {
                    s.buffered_cost = 0;
                };
                s.coalesce_cost += c;
                if ((s.emitted_count + 1u8) != u) {
                    s.order_violated = true;
                };
                s.emitted_count += 1u8;
                s.frontier_step += 1u8;
                continue;
            };
            break;
        }
    };
    s
}

// apps/bgrep/parallel_tests.blood:235
pub fn spec_claim_flush_and_wakes(
    mut in_s: ParState,
    mut worker: u8,
    mut fault: ParFault,
) -> ParState {
    if in_s.epipe {
        let mut cs: ParState = in_s;
        cs.stack_bits = 0u16;
        cs.stack_len = 0u8;
        cs.pending_units = 0u8;
        if !(matches!(fault, ParFault::EpipeForgetWakeClose)) {
            cs.wake_closed = true;
        };
        return set_worker(cs, worker, WorkerPhase::Idle);
    };
    let mut s: ParState = spec_drain_frontier(in_s, fault);
    let mut next_ph: WorkerPhase = WorkerPhase::Idle;
    let mut can_flush: bool = (!(s.flushing)
        && ((s.coalesce_errs > 0)
            || ((s.coalesce_cost > 0)
                && (((s.pending_units == 0) || (s.coalesce_cost >= SPEC_FLUSH_BYTES))
                    || (live_spec_cost(s) >= SPEC_SOFT_CAP)))));
    if can_flush {
        s.flushing = true;
        let mut took_cost: u8 = s.coalesce_cost;
        s.coalesce_cost = 0;
        s.coalesce_errs = 0;
        next_ph = WorkerPhase::Flushing {
            chunk_cost: took_cost,
        };
    };
    if (s.pending_units == 0) && !(s.flushing) && (s.coalesce_cost == 0) && (s.coalesce_errs == 0) {
        s.wake_closed = true;
    } else if !(s.wake_closed) && (s.parked_waiters > 0) {
        if let Some(_) = (spec_find_admissible(s, fault)) {
            s.parked_waiters -= 1u8;
            if !(matches!(fault, ParFault::DropWakeTokenOnSteal)) {
                s.wake_tokens += 1u8;
            };
        };
    };
    set_worker(s, worker, next_ph)
}

// apps/bgrep/parallel_tests.blood:269
pub fn make_init_state(mut sort_paths: bool) -> ParState {
    let (ba, la) = stack_push(0u16, 0u8, 0u8);
    let (b0, l0) = stack_push(ba, la, 4u8);
    let (b1, l1) = stack_push(b0, l0, 3u8);
    let (b2, l2) = stack_push(b1, l1, 2u8);
    ParState {
        w0: WorkerPhase::Idle,
        w1: WorkerPhase::Idle,
        sort_paths: sort_paths,
        fd_avail: 1,
        fd_in_flight: 0,
        fd_waiters: 0,
        fd_wake_tokens: 0,
        stack_bits: b2,
        stack_len: l2,
        dir1_listed: false,
        dir1_err_pending: false,
        batch_ready_mask: 0,
        frontier_step: 0,
        buffered_cost: 0,
        in_flight_reserved: 0,
        coalesce_cost: 0,
        coalesce_errs: 0,
        flushing: false,
        pending_units: 4,
        parked_waiters: 0,
        wake_tokens: 0,
        wake_closed: false,
        had_error: false,
        emitted_count: 0,
        order_violated: false,
        epipe: false,
    }
}

// apps/bgrep/parallel_tests.blood:304
pub fn is_terminated_cleanly(mut s: ParState) -> bool {
    ((((matches!(s.w0, WorkerPhase::Exited)) && (matches!(s.w1, WorkerPhase::Exited)))
        && !(s.flushing))
        && (s.fd_in_flight == 0))
}

// apps/bgrep/parallel_tests.blood:309
pub fn BgrepParSpec_canonical(mut _m: BgrepParSpec, mut s: ParState) -> ParState {
    if (s.w1 < s.w0) {
        ParState {
            w0: s.w1,
            w1: s.w0,
            ..s
        }
    } else {
        s
    }
}

// apps/bgrep/parallel_tests.blood:319
pub fn BgrepParSpec_init(mut m: BgrepParSpec, mut out: &mut Vec<ParState>) -> () {
    match m.sort_mode {
        Some(sp) => (*out).push(make_init_state(sp)),
        None => {
            (*out).push(make_init_state(true));
            (*out).push(make_init_state(false));
        }
    };
}

// apps/bgrep/parallel_tests.blood:329
pub fn BgrepParSpec_actions(mut m: BgrepParSpec, mut s: ParState, mut out: &mut Vec<ParAct>) -> () {
    if is_terminated_cleanly(s) {
        (*out).push(ParAct::IdleDone);
        return ();
    };
    for w in 0u8..2u8 {
        match get_worker(s, w) {
            WorkerPhase::Idle => (*out).push(ParAct::WorkerPop { w: w }),
            WorkerPhase::ParkedReorder | WorkerPhase::ParkedHoldFd => {
                if (s.wake_closed || (s.wake_tokens > 0)) {
                    (*out).push(ParAct::WorkerRecvWake { w: w });
                };
            }
            WorkerPhase::WaitFd { .. } => {
                if (s.fd_avail > 0) && ((s.fd_waiters == 0) || (s.fd_wake_tokens > 0)) {
                    (*out).push(ParAct::WorkerAcquireFd { w: w });
                };
            }
            WorkerPhase::ExecUnit { .. } => (*out).push(ParAct::WorkerExecComplete { w: w }),
            WorkerPhase::Flushing { .. } => {
                (*out).push(ParAct::WorkerFlushStep { w: w });
                if m.allow_epipe && !(s.epipe) {
                    (*out).push(ParAct::WorkerFlushEpipe { w: w });
                };
            }
            WorkerPhase::Exited => (),
        };
    }
}

// apps/bgrep/parallel_tests.blood:359
pub fn BgrepParSpec_step(mut m: BgrepParSpec, mut s: ParState, mut a: ParAct) -> Option<ParState> {
    match a {
        ParAct::IdleDone => {
            if is_terminated_cleanly(s) {
                Some(s)
            } else {
                None
            }
        }
        ParAct::WorkerPop { w: w } => {
            if !(matches!(get_worker(s, w), WorkerPhase::Idle)) {
                return None;
            };
            if s.epipe {
                let mut es: ParState = s;
                es.stack_bits = 0u16;
                es.stack_len = 0u8;
                es.pending_units = 0u8;
                if !(matches!(m.fault, ParFault::EpipeForgetWakeClose)) {
                    es.wake_closed = true;
                };
                return Some(set_worker(es, w, WorkerPhase::Exited));
            };
            if (s.pending_units == 0) {
                let mut done_s: ParState = spec_drain_frontier(s, m.fault);
                if !(done_s.flushing) && ((done_s.coalesce_cost > 0) || (done_s.coalesce_errs > 0))
                {
                    done_s.flushing = true;
                    let mut chunk: u8 = done_s.coalesce_cost;
                    done_s.coalesce_cost = 0;
                    done_s.coalesce_errs = 0;
                    return Some(set_worker(
                        done_s,
                        w,
                        WorkerPhase::Flushing { chunk_cost: chunk },
                    ));
                };
                if !(done_s.flushing) {
                    done_s.wake_closed = true;
                    return Some(set_worker(done_s, w, WorkerPhase::Exited));
                };
                done_s.parked_waiters += 1u8;
                return Some(set_worker(done_s, w, WorkerPhase::ParkedReorder));
            };
            if (matches!(m.fault, ParFault::HoldFdAcrossReorderWait))
                && let None = (spec_find_admissible(s, m.fault))
            {
                if (s.fd_avail > 0) {
                    let mut inv: ParState = s;
                    inv.fd_avail -= 1u8;
                    inv.fd_in_flight += 1u8;
                    inv.parked_waiters += 1u8;
                    return Some(set_worker(inv, w, WorkerPhase::ParkedHoldFd));
                };
            };
            match spec_find_admissible(s, m.fault) {
                Some((idx, is_exact)) => {
                    let (nb, nl, u) = stack_swap_pop(s.stack_bits, s.stack_len, idx);
                    let mut resv: u8 = if ((u == 0) || is_exact) { 0 } else { 1 };
                    let mut ns: ParState = ParState {
                        stack_bits: nb,
                        stack_len: nl,
                        in_flight_reserved: (s.in_flight_reserved + resv),
                        ..s
                    };
                    if (ns.fd_avail > 0) && (ns.fd_wake_tokens == 0) {
                        ns.fd_avail -= 1u8;
                        ns.fd_in_flight += 1u8;
                        Some(set_worker(
                            ns,
                            w,
                            WorkerPhase::ExecUnit {
                                unit: u,
                                reserved: resv,
                            },
                        ))
                    } else {
                        ns.fd_waiters += 1u8;
                        Some(set_worker(
                            ns,
                            w,
                            WorkerPhase::WaitFd {
                                unit: u,
                                reserved: resv,
                            },
                        ))
                    }
                }
                None => {
                    let mut ws: ParState = s;
                    ws.parked_waiters += 1u8;
                    Some(set_worker(ws, w, WorkerPhase::ParkedReorder))
                }
            }
        }
        ParAct::WorkerRecvWake { w: w } => {
            let mut ph: WorkerPhase = get_worker(s, w);
            if !((matches!(ph, WorkerPhase::ParkedReorder))
                || (matches!(ph, WorkerPhase::ParkedHoldFd)))
            {
                return None;
            };
            let mut held_fd: bool = matches!(ph, WorkerPhase::ParkedHoldFd);
            if s.wake_closed {
                let mut cs: ParState = s;
                if held_fd {
                    cs.fd_avail += 1u8;
                    cs.fd_in_flight -= 1u8;
                };
                return Some(set_worker(cs, w, WorkerPhase::Exited));
            };
            if (s.wake_tokens == 0) {
                return None;
            };
            let mut ws: ParState = s;
            ws.wake_tokens -= 1u8;
            if held_fd {
                ws.fd_avail += 1u8;
                ws.fd_in_flight -= 1u8;
                if (ws.fd_waiters > 0) {
                    ws.fd_waiters -= 1u8;
                    ws.fd_wake_tokens += 1u8;
                };
            };
            Some(set_worker(ws, w, WorkerPhase::Idle))
        }
        ParAct::WorkerAcquireFd { w: w } => {
            let WorkerPhase::WaitFd {
                unit: unit,
                reserved: reserved,
            } = (get_worker(s, w))
            else {
                return None;
            };
            if (s.fd_avail == 0) {
                return None;
            };
            let mut ns: ParState = s;
            if (ns.fd_wake_tokens > 0) {
                ns.fd_wake_tokens -= 1u8;
            } else if (ns.fd_waiters > 0) {
                ns.fd_waiters -= 1u8;
            } else {
                return None;
            };
            ns.fd_avail -= 1u8;
            ns.fd_in_flight += 1u8;
            Some(set_worker(
                ns,
                w,
                WorkerPhase::ExecUnit {
                    unit: unit,
                    reserved: reserved,
                },
            ))
        }
        ParAct::WorkerExecComplete { w: w } => {
            let WorkerPhase::ExecUnit {
                unit: unit,
                reserved: reserved,
            } = (get_worker(s, w))
            else {
                return None;
            };
            let mut ns: ParState = s;
            ns.fd_avail += 1u8;
            ns.fd_in_flight -= 1u8;
            if (ns.fd_waiters > 0) {
                ns.fd_waiters -= 1u8;
                ns.fd_wake_tokens += 1u8;
            };
            if (ns.in_flight_reserved >= reserved) {
                ns.in_flight_reserved -= reserved;
            } else {
                ns.in_flight_reserved = 0;
            };
            if ns.epipe {
                ns.stack_bits = 0u16;
                ns.stack_len = 0u8;
                ns.pending_units = 0u8;
                return Some(spec_claim_flush_and_wakes(ns, w, m.fault));
            };
            if (unit == 0) {
                let (nb, nl) = stack_push(ns.stack_bits, ns.stack_len, 1u8);
                ns.stack_bits = nb;
                ns.stack_len = nl;
                ns.dir1_listed = true;
                if ns.sort_paths {
                    ns.dir1_err_pending = true;
                } else if !(matches!(m.fault, ParFault::SortNoneDropWalkErrors)) {
                    ns.had_error = true;
                    ns.coalesce_errs += 1u8;
                } else {
                    ns.dir1_err_pending = true;
                };
            } else {
                if (ns.pending_units > 0) {
                    ns.pending_units -= 1u8;
                };
                let mut c: u8 = unit_cost(unit);
                if ns.sort_paths {
                    ns.batch_ready_mask = (ns.batch_ready_mask | (1u8 << unit));
                    ns.buffered_cost += c;
                } else {
                    ns.coalesce_cost += c;
                    ns.emitted_count += 1u8;
                };
            };
            Some(spec_claim_flush_and_wakes(ns, w, m.fault))
        }
        ParAct::WorkerFlushStep { w: w } => {
            if !(matches!(get_worker(s, w), WorkerPhase::Flushing { .. })) {
                return None;
            };
            let mut ns: ParState = s;
            ns.flushing = false;
            Some(spec_claim_flush_and_wakes(ns, w, m.fault))
        }
        ParAct::WorkerFlushEpipe { w: w } => {
            if ((!(m.allow_epipe) || s.epipe)
                || !(matches!(get_worker(s, w), WorkerPhase::Flushing { .. })))
            {
                return None;
            };
            let mut ns: ParState = s;
            ns.epipe = true;
            ns.flushing = false;
            ns.stack_bits = 0u16;
            ns.stack_len = 0u8;
            ns.pending_units = 0u8;
            if !(matches!(m.fault, ParFault::EpipeForgetWakeClose)) {
                ns.wake_closed = true;
            };
            Some(set_worker(ns, w, WorkerPhase::Idle))
        }
    }
}

// apps/bgrep/parallel_tests.blood:538
pub fn BgrepParSpec_check(
    mut _m: BgrepParSpec,
    mut s: ParState,
    mut broken: &mut Vec<verify_FailureId>,
) -> () {
    let mut fd_holders: u8 = ((if ((matches!(s.w0, WorkerPhase::ExecUnit { .. }))
        || (matches!(s.w0, WorkerPhase::ParkedHoldFd)))
    {
        1u8
    } else {
        0u8
    }) + (if ((matches!(s.w1, WorkerPhase::ExecUnit { .. }))
        || (matches!(s.w1, WorkerPhase::ParkedHoldFd)))
    {
        1u8
    } else {
        0u8
    }));
    if (((s.fd_avail + s.fd_in_flight) != 1u8) || (s.fd_in_flight != fd_holders)) {
        (*broken).push(verify_FailureId_invariant(
            "fd".to_owned(),
            verify_FailureKind::Custom {
                value: "conservation".to_owned(),
            },
        ));
    };
    let mut fd_waiting: u8 = ((if let WorkerPhase::WaitFd { .. } = (s.w0) {
        1u8
    } else {
        0u8
    }) + (if let WorkerPhase::WaitFd { .. } = (s.w1) {
        1u8
    } else {
        0u8
    }));
    if (fd_waiting != (s.fd_waiters + s.fd_wake_tokens)) {
        (*broken).push(verify_FailureId_invariant(
            "fd".to_owned(),
            verify_FailureKind::Custom {
                value: "no_lost_wake".to_owned(),
            },
        ));
    };
    if !(s.wake_closed) {
        let mut parked: u8 = ((if ((matches!(s.w0, WorkerPhase::ParkedReorder))
            || (matches!(s.w0, WorkerPhase::ParkedHoldFd)))
        {
            1u8
        } else {
            0u8
        }) + (if ((matches!(s.w1, WorkerPhase::ParkedReorder))
            || (matches!(s.w1, WorkerPhase::ParkedHoldFd)))
        {
            1u8
        } else {
            0u8
        }));
        if (parked != (s.parked_waiters + s.wake_tokens)) {
            (*broken).push(verify_FailureId_invariant(
                "wake".to_owned(),
                verify_FailureKind::Custom {
                    value: "no_lost_wake".to_owned(),
                },
            ));
        };
    };
    if s.order_violated {
        (*broken).push(verify_FailureId_invariant(
            "reorder".to_owned(),
            verify_FailureKind::Custom {
                value: "exact_dfs_order".to_owned(),
            },
        ));
    };
    if (live_spec_cost(s) > (SPEC_HARD_CAP + 1u8)) {
        (*broken).push(verify_FailureId_invariant(
            "reorder".to_owned(),
            verify_FailureKind::Custom {
                value: "hard_memory_bound".to_owned(),
            },
        ));
    };
    if (matches!(s.w0, WorkerPhase::Exited)) && (matches!(s.w1, WorkerPhase::Exited)) {
        if !(s.epipe)
            && (((s.dir1_err_pending || (s.coalesce_errs != 0)) || !(s.had_error))
                || (s.emitted_count != 4u8))
        {
            (*broken).push(verify_FailureId_invariant(
                "errors".to_owned(),
                verify_FailureKind::Custom {
                    value: "exit_code_2".to_owned(),
                },
            ));
        };
    };
}

// apps/bgrep/parallel_tests.blood:568
pub fn BgrepParSpec_action_name(mut _m: BgrepParSpec, mut a: ParAct) -> String {
    match a {
        ParAct::WorkerPop { w: w } => {
            format!("w{}_pop", w)
        }
        ParAct::WorkerRecvWake { w: w } => {
            format!("w{}_recv_wake", w)
        }
        ParAct::WorkerAcquireFd { w: w } => {
            format!("w{}_acquire_fd", w)
        }
        ParAct::WorkerExecComplete { w: w } => {
            format!("w{}_complete", w)
        }
        ParAct::WorkerFlushStep { w: w } => {
            format!("w{}_flush", w)
        }
        ParAct::WorkerFlushEpipe { w: w } => {
            format!("w{}_flush_epipe", w)
        }
        ParAct::IdleDone => "terminated".to_owned(),
    }
}

// apps/bgrep/parallel_tests.blood:582
#[derive(Clone, Debug, PartialEq, Copy)]
pub enum ParPred {
    TerminatedCleanly,
    AnyParkedReorder,
    ReorderProgress,
    AnyWaitFd,
    FdProgress,
}

// apps/bgrep/parallel_tests.blood:591
#[derive(Clone, Debug, PartialEq, Copy)]
pub enum ParLaw {
    WorkerStep,
    FdStep,
    FlushStep,
}

// apps/bgrep/parallel_tests.blood:598
pub fn BgrepParSpec_holds(mut _m: BgrepParSpec, mut p: ParPred, mut s: ParState) -> bool {
    match p {
        ParPred::TerminatedCleanly => is_terminated_cleanly(s),
        ParPred::AnyParkedReorder => {
            ((matches!(s.w0, WorkerPhase::ParkedReorder))
                || (matches!(s.w1, WorkerPhase::ParkedReorder)))
        }
        ParPred::ReorderProgress => {
            ((!((matches!(s.w0, WorkerPhase::ParkedReorder))
                || (matches!(s.w1, WorkerPhase::ParkedReorder)))
                || (s.wake_tokens > 0))
                || s.wake_closed)
        }
        ParPred::AnyWaitFd => {
            ((matches!(s.w0, WorkerPhase::WaitFd { .. }))
                || (matches!(s.w1, WorkerPhase::WaitFd { .. })))
        }
        ParPred::FdProgress => {
            (!((matches!(s.w0, WorkerPhase::WaitFd { .. }))
                || (matches!(s.w1, WorkerPhase::WaitFd { .. })))
                || (s.fd_avail > 0))
        }
    }
}

// apps/bgrep/parallel_tests.blood:608
pub fn BgrepParSpec_law(mut _m: BgrepParSpec, mut a: ParAct) -> Option<ParLaw> {
    match a {
        ParAct::WorkerPop { .. }
        | ParAct::WorkerRecvWake { .. }
        | ParAct::WorkerExecComplete { .. } => Some(ParLaw::WorkerStep),
        ParAct::WorkerAcquireFd { .. } => Some(ParLaw::FdStep),
        ParAct::WorkerFlushStep { .. } | ParAct::WorkerFlushEpipe { .. } => Some(ParLaw::FlushStep),
        ParAct::IdleDone => None,
    }
}

// apps/bgrep/parallel_tests.blood:617
pub fn BgrepParSpec_law_bit(mut _m: BgrepParSpec, mut law: ParLaw) -> u8 {
    match law {
        ParLaw::WorkerStep => 0,
        ParLaw::FdStep => 1,
        ParLaw::FlushStep => 2,
    }
}

// apps/bgrep/parallel_tests.blood:625
pub fn BgrepParSpec_properties(
    mut _m: BgrepParSpec,
    mut props: &mut Vec<verify_Property<ParPred>>,
    mut fair: &mut Vec<verify_Fairness<ParLaw>>,
) -> () {
    (*props).push(verify_Property::EventuallyAlways {
        pred: ParPred::TerminatedCleanly,
    });
    (*props).push(verify_Property::LeadsTo {
        trigger: ParPred::AnyParkedReorder,
        response: ParPred::ReorderProgress,
    });
    (*props).push(verify_Property::LeadsTo {
        trigger: ParPred::AnyWaitFd,
        response: ParPred::FdProgress,
    });
    (*fair).push(verify_Fairness::Weak {
        law: ParLaw::WorkerStep,
    });
    (*fair).push(verify_Fairness::Weak {
        law: ParLaw::FdStep,
    });
    (*fair).push(verify_Fairness::Weak {
        law: ParLaw::FlushStep,
    });
}

// apps/bgrep/parallel_tests.blood:643
#[derive(Clone, Debug, PartialEq, Copy, Eq, Hash)]
pub enum SinkWorkerObs {
    Idle,
    Parked,
    Exec {
        unit: u8,
        reserved: u8,
    },
    Flushing {
        chunk_bytes: u8,
        chunk_errs: u8,
        chunk_seq: u16,
    },
    Exited,
}

// apps/bgrep/parallel_tests.blood:656
#[derive(Clone, Debug, PartialEq, Copy, Eq, Hash)]
pub struct ReorderSpecState {
    pub w0: SinkWorkerObs,
    pub w1: SinkWorkerObs,
    pub heap_mask: u8,
    pub dir1_listed: bool,
    pub dir1_err_pending: bool,
    pub ready_mask: u8,
    pub frontier_pos: u8,
    pub buffered_bytes: u8,
    pub in_flight_reserved: u8,
    pub coalesce_bytes: u8,
    pub coalesce_seq: u16,
    pub coalesce_errs: u8,
    pub active_flush_bytes: u8,
    pub flushing: bool,
    pub pending_units: u8,
    pub parked_waiters: u8,
    pub wake_tokens: u8,
    pub wake_closed: bool,
    pub had_error: bool,
    pub flushed_seq: u16,
    pub flushed_len: u8,
    pub flushed_errs: u8,
}

// apps/bgrep/parallel_tests.blood:682
#[derive(Clone, Debug, PartialEq, Copy)]
pub enum ReorderAct {
    Pop { w: u8 },
    RecvWake { w: u8 },
    Complete { w: u8 },
    Flush { w: u8 },
    IdleDone,
}

// apps/bgrep/parallel_tests.blood:691
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct ReorderSinkSpec {}

// apps/bgrep/parallel_tests.blood:694
#[inline]
pub fn seq_append_digit(mut seq: u16, mut len: u8, mut digit: u8) -> (u16, u8) {
    let mut shift: u16 = ((len as u16) * 3u16);
    ((seq | (((digit as u16) & 7u16) << shift)), (len + 1u8))
}

// apps/bgrep/parallel_tests.blood:700
#[inline]
pub fn seq_concat(
    mut dst_seq: u16,
    mut dst_len: u8,
    mut src_seq: u16,
    mut src_len: u8,
) -> (u16, u8) {
    let mut seq: u16 = dst_seq;
    let mut len: u8 = dst_len;
    for i in 0u8..src_len {
        let mut d: u8 = (((src_seq >> ((i as u16) * 3u16)) & 7u16) as u8);
        let (ns, nl) = seq_append_digit(seq, len, d);
        seq = ns;
        len = nl;
    }
    (seq, len)
}

// apps/bgrep/parallel_tests.blood:713
#[inline]
pub fn sink_get_w(mut s: ReorderSpecState, mut w: u8) -> SinkWorkerObs {
    if (w == 0) { s.w0 } else { s.w1 }
}

// apps/bgrep/parallel_tests.blood:718
#[inline]
pub fn sink_set_w(mut s: ReorderSpecState, mut w: u8, mut ph: SinkWorkerObs) -> ReorderSpecState {
    if (w == 0) {
        ReorderSpecState { w0: ph, ..s }
    } else {
        ReorderSpecState { w1: ph, ..s }
    }
}

// apps/bgrep/parallel_tests.blood:723
#[inline]
pub fn sink_live_bytes(mut s: ReorderSpecState) -> u8 {
    ((s.buffered_bytes + s.coalesce_bytes) + s.active_flush_bytes)
}

// apps/bgrep/parallel_tests.blood:728
#[inline]
pub fn sink_is_exact_unit(mut s: ReorderSpecState, mut u: u8) -> bool {
    ((s.frontier_pos <= 4u8) && (u == s.frontier_pos))
}

// apps/bgrep/parallel_tests.blood:733
pub fn sink_spec_admissible(mut s: ReorderSpecState) -> Option<(u8, bool)> {
    if (s.heap_mask == 0u8) {
        return None;
    };
    let mut min_u: u8 = 255u8;
    for u in 0u8..5u8 {
        if ((s.heap_mask & (1u8 << u)) != 0u8) {
            min_u = u;
            break;
        };
    }
    if (min_u == 255u8) {
        return None;
    };
    let mut live: u8 = sink_live_bytes(s);
    if ((live + s.in_flight_reserved) < SPEC_SOFT_CAP) {
        return Some((min_u, sink_is_exact_unit(s, min_u)));
    };
    if s.flushing && (live >= SPEC_HARD_CAP) {
        return None;
    };
    if sink_is_exact_unit(s, min_u) {
        return Some((min_u, true));
    };
    for u in 0u8..5u8 {
        if ((s.heap_mask & (1u8 << u)) != 0u8) && sink_is_exact_unit(s, u) {
            return Some((u, true));
        };
    }
    if ((live + s.in_flight_reserved) < SPEC_HARD_CAP) {
        return Some((min_u, false));
    };
    None
}

// apps/bgrep/parallel_tests.blood:758
pub fn sink_spec_drain(mut in_s: ReorderSpecState) -> ReorderSpecState {
    let mut s: ReorderSpecState = in_s;
    {
        loop {
            if (s.frontier_pos == 0u8) {
                if !(s.dir1_listed) {
                    break;
                };
                if s.dir1_err_pending {
                    s.dir1_err_pending = false;
                    s.had_error = true;
                    s.coalesce_errs += 1u8;
                };
                s.frontier_pos = 1u8;
                continue;
            };
            if (s.frontier_pos >= 1u8) && (s.frontier_pos <= 4u8) {
                let mut u: u8 = s.frontier_pos;
                let mut bit: u8 = (1u8 << u);
                if ((s.ready_mask & bit) == 0u8) {
                    break;
                };
                if (s.coalesce_bytes >= SPEC_MAX_COALESCE) {
                    break;
                };
                s.ready_mask = (s.ready_mask & !(bit));
                if (s.buffered_bytes >= 1u8) {
                    s.buffered_bytes -= 1u8;
                } else {
                    s.buffered_bytes = 0u8;
                };
                let (ns, nl) = seq_append_digit(s.coalesce_seq, s.coalesce_bytes, u);
                s.coalesce_seq = ns;
                s.coalesce_bytes = nl;
                s.frontier_pos += 1u8;
                continue;
            };
            break;
        }
    };
    s
}

// apps/bgrep/parallel_tests.blood:789
pub fn sink_spec_claim(mut in_s: ReorderSpecState, mut w: u8) -> ReorderSpecState {
    let mut s: ReorderSpecState = sink_spec_drain(in_s);
    let mut next_ph: SinkWorkerObs = SinkWorkerObs::Idle;
    if !(s.flushing) && ((s.coalesce_errs > 0u8) || (s.coalesce_bytes > 0u8)) {
        s.flushing = true;
        let mut cb: u8 = s.coalesce_bytes;
        let mut ce: u8 = s.coalesce_errs;
        let mut cs: u16 = s.coalesce_seq;
        s.active_flush_bytes = cb;
        s.coalesce_bytes = 0u8;
        s.coalesce_seq = 0u16;
        s.coalesce_errs = 0u8;
        next_ph = SinkWorkerObs::Flushing {
            chunk_bytes: cb,
            chunk_errs: ce,
            chunk_seq: cs,
        };
    };
    if (s.pending_units == 0u8) {
        s.wake_closed = true;
    } else if !(s.wake_closed) && (s.parked_waiters > 0u8) {
        if let Some(_) = (sink_spec_admissible(s)) {
            s.parked_waiters -= 1u8;
            s.wake_tokens += 1u8;
        };
    };
    sink_set_w(s, w, next_ph)
}

// apps/bgrep/parallel_tests.blood:814
pub fn sink_spec_init() -> ReorderSpecState {
    ReorderSpecState {
        w0: SinkWorkerObs::Idle,
        w1: SinkWorkerObs::Idle,
        heap_mask: 29u8,
        dir1_listed: false,
        dir1_err_pending: false,
        ready_mask: 0u8,
        frontier_pos: 0u8,
        buffered_bytes: 0u8,
        in_flight_reserved: 0u8,
        coalesce_bytes: 0u8,
        coalesce_seq: 0u16,
        coalesce_errs: 0u8,
        active_flush_bytes: 0u8,
        flushing: false,
        pending_units: 4u8,
        parked_waiters: 0u8,
        wake_tokens: 0u8,
        wake_closed: false,
        had_error: false,
        flushed_seq: 0u16,
        flushed_len: 0u8,
        flushed_errs: 0u8,
    }
}

// apps/bgrep/parallel_tests.blood:842
pub fn sink_spec_terminated(mut s: ReorderSpecState) -> bool {
    (((matches!(s.w0, SinkWorkerObs::Exited)) && (matches!(s.w1, SinkWorkerObs::Exited)))
        && !(s.flushing))
}

// apps/bgrep/parallel_tests.blood:847
pub fn ReorderSinkSpec_init(mut _m: ReorderSinkSpec, mut out: &mut Vec<ReorderSpecState>) -> () {
    (*out).push(sink_spec_init());
}

// apps/bgrep/parallel_tests.blood:851
pub fn ReorderSinkSpec_actions(
    mut _m: ReorderSinkSpec,
    mut s: ReorderSpecState,
    mut out: &mut Vec<ReorderAct>,
) -> () {
    if sink_spec_terminated(s) {
        (*out).push(ReorderAct::IdleDone);
        return ();
    };
    for w in 0u8..2u8 {
        match sink_get_w(s, w) {
            SinkWorkerObs::Idle => (*out).push(ReorderAct::Pop { w: w }),
            SinkWorkerObs::Parked => {
                if (s.wake_closed || (s.wake_tokens > 0u8)) {
                    (*out).push(ReorderAct::RecvWake { w: w });
                };
            }
            SinkWorkerObs::Exec { .. } => (*out).push(ReorderAct::Complete { w: w }),
            SinkWorkerObs::Flushing { .. } => (*out).push(ReorderAct::Flush { w: w }),
            SinkWorkerObs::Exited => (),
        };
    }
}

// apps/bgrep/parallel_tests.blood:871
pub fn ReorderSinkSpec_step(
    mut _m: ReorderSinkSpec,
    mut s: ReorderSpecState,
    mut a: ReorderAct,
) -> Option<ReorderSpecState> {
    match a {
        ReorderAct::IdleDone => {
            if sink_spec_terminated(s) {
                Some(s)
            } else {
                None
            }
        }
        ReorderAct::Pop { w: w } => {
            if !(matches!(sink_get_w(s, w), SinkWorkerObs::Idle)) {
                return None;
            };
            if (s.pending_units == 0u8) {
                return Some(sink_set_w(s, w, SinkWorkerObs::Exited));
            };
            match sink_spec_admissible(s) {
                Some((u, is_exact)) => {
                    let mut resv: u8 = if ((u == 0u8) || is_exact) { 0u8 } else { 1u8 };
                    let mut ns: ReorderSpecState = ReorderSpecState {
                        heap_mask: (s.heap_mask & !(1u8 << u)),
                        in_flight_reserved: (s.in_flight_reserved + resv),
                        ..s
                    };
                    Some(sink_set_w(
                        ns,
                        w,
                        SinkWorkerObs::Exec {
                            unit: u,
                            reserved: resv,
                        },
                    ))
                }
                None => {
                    let mut ws: ReorderSpecState = s;
                    ws.parked_waiters += 1u8;
                    Some(sink_set_w(ws, w, SinkWorkerObs::Parked))
                }
            }
        }
        ReorderAct::RecvWake { w: w } => {
            if !(matches!(sink_get_w(s, w), SinkWorkerObs::Parked)) {
                return None;
            };
            if s.wake_closed {
                return Some(sink_set_w(s, w, SinkWorkerObs::Exited));
            };
            if (s.wake_tokens == 0u8) {
                return None;
            };
            let mut ws: ReorderSpecState = s;
            ws.wake_tokens -= 1u8;
            Some(sink_set_w(ws, w, SinkWorkerObs::Idle))
        }
        ReorderAct::Complete { w: w } => {
            let SinkWorkerObs::Exec {
                unit: unit,
                reserved: reserved,
            } = (sink_get_w(s, w))
            else {
                return None;
            };
            let mut ns: ReorderSpecState = s;
            ns.in_flight_reserved = if (ns.in_flight_reserved >= reserved) {
                (ns.in_flight_reserved - reserved)
            } else {
                0u8
            };
            if (unit == 0u8) {
                ns.heap_mask = (ns.heap_mask | (1u8 << 1u8));
                ns.dir1_listed = true;
                ns.dir1_err_pending = true;
            } else {
                if (ns.pending_units > 0u8) {
                    ns.pending_units -= 1u8;
                };
                ns.ready_mask = (ns.ready_mask | (1u8 << unit));
                ns.buffered_bytes += 1u8;
            };
            Some(sink_spec_claim(ns, w))
        }
        ReorderAct::Flush { w: w } => {
            let SinkWorkerObs::Flushing {
                chunk_bytes: chunk_bytes,
                chunk_errs: chunk_errs,
                chunk_seq: chunk_seq,
            } = (sink_get_w(s, w))
            else {
                return None;
            };
            let mut ns: ReorderSpecState = s;
            let (fs, fl) = seq_concat(ns.flushed_seq, ns.flushed_len, chunk_seq, chunk_bytes);
            ns.flushed_seq = fs;
            ns.flushed_len = fl;
            ns.flushed_errs += chunk_errs;
            ns.flushing = false;
            ns.active_flush_bytes = 0u8;
            Some(sink_spec_claim(ns, w))
        }
    }
}

// apps/bgrep/parallel_tests.blood:935
pub fn ReorderSinkSpec_check(
    mut _m: ReorderSinkSpec,
    mut s: ReorderSpecState,
    mut broken: &mut Vec<verify_FailureId>,
) -> () {
    let mut expected_1234: u16 = (((1u16 | (2u16 << 3u16)) | (3u16 << 6u16)) | (4u16 << 9u16));
    for i in 0u8..s.flushed_len {
        let mut got_d: u8 = (((s.flushed_seq >> ((i as u16) * 3u16)) & 7u16) as u8);
        if (got_d != (i + 1u8)) {
            (*broken).push(verify_FailureId_invariant(
                "reorder_sink".to_owned(),
                verify_FailureKind::Custom {
                    value: "exact_dfs_order".to_owned(),
                },
            ));
        };
    }
    if (sink_live_bytes(s) > (SPEC_HARD_CAP + 1u8)) {
        (*broken).push(verify_FailureId_invariant(
            "reorder_sink".to_owned(),
            verify_FailureKind::Custom {
                value: "hard_memory_bound".to_owned(),
            },
        ));
    };
    if !(s.wake_closed) {
        let mut parked: u8 = ((if let SinkWorkerObs::Parked = (s.w0) {
            1u8
        } else {
            0u8
        }) + (if let SinkWorkerObs::Parked = (s.w1) {
            1u8
        } else {
            0u8
        }));
        if (parked != (s.parked_waiters + s.wake_tokens)) {
            (*broken).push(verify_FailureId_invariant(
                "reorder_sink".to_owned(),
                verify_FailureKind::Custom {
                    value: "no_lost_wake".to_owned(),
                },
            ));
        };
    };
    if sink_spec_terminated(s) {
        if ((((((s.flushed_len != 4u8) || (s.flushed_seq != expected_1234))
            || (s.flushed_errs != 1u8))
            || !(s.had_error))
            || (s.buffered_bytes != 0u8))
            || (s.in_flight_reserved != 0u8))
        {
            (*broken).push(verify_FailureId_invariant(
                "reorder_sink".to_owned(),
                verify_FailureKind::Custom {
                    value: "complete_ordered_drain".to_owned(),
                },
            ));
        };
    };
}

// apps/bgrep/parallel_tests.blood:961
pub fn ReorderSinkSpec_action_name(mut _m: ReorderSinkSpec, mut a: ReorderAct) -> String {
    match a {
        ReorderAct::Pop { w: w } => {
            format!("w{}_pop", w)
        }
        ReorderAct::RecvWake { w: w } => {
            format!("w{}_recv_wake", w)
        }
        ReorderAct::Complete { w: w } => {
            format!("w{}_complete", w)
        }
        ReorderAct::Flush { w: w } => {
            format!("w{}_flush", w)
        }
        ReorderAct::IdleDone => "terminated".to_owned(),
    }
}

// apps/bgrep/parallel_tests.blood:973
#[derive(Clone, Debug, PartialEq)]
pub enum RealWorkerSlot {
    Idle,
    Parked,
    ExecDir {
        dir_id: u32,
        depth: u32,
    },
    ExecFiles {
        dir_id: u32,
        batch_idx: u32,
        reserved: usize,
    },
    Flushing {
        out_chunk: Bytes,
        err_chunk: Vec<String>,
    },
    Exited,
}

// apps/bgrep/parallel_tests.blood:983
#[derive(Clone, Debug, PartialEq)]
pub struct DirSlotSnap {
    pub dir_rel: String,
    pub rel_off: u32,
    pub parent_dir_id: u32,
    pub parent_step_idx: u32,
    pub dfs_lo: usize,
    pub dfs_hi: usize,
    pub listed: bool,
    pub errors_emitted: bool,
    pub walk_errors: Vec<String>,
    pub plan: Vec<PlanStep>,
    pub batches: Vec<Option<Vec<u8>>>,
    pub batch_done: Vec<bool>,
}

// apps/bgrep/parallel_tests.blood:999
#[derive(Clone, Debug, PartialEq, Copy)]
pub enum WorkItemSnap {
    Dir {
        dir_id: u32,
        dfs_key: usize,
        depth: u32,
    },
    Files {
        dir_id: u32,
        dfs_key: usize,
        step_idx: u32,
        batch_idx: u32,
        reserved: usize,
    },
}

// apps/bgrep/parallel_tests.blood:1005
#[derive(Clone, Debug, PartialEq)]
pub enum WorkerSlotSnap {
    Idle,
    Parked,
    ExecDir {
        dir_id: u32,
        depth: u32,
    },
    ExecFiles {
        dir_id: u32,
        batch_idx: u32,
        reserved: usize,
    },
    Flushing {
        out_bytes: Vec<u8>,
        err_chunk: Vec<String>,
    },
    Exited,
}

// apps/bgrep/parallel_tests.blood:1015
#[derive(Clone, Debug, PartialEq)]
pub struct ReorderSnap {
    pub dirs: Vec<DirSlotSnap>,
    pub work_heap: Vec<WorkItemSnap>,
    pub frontier: Vec<FrontierFrame>,
    pub coalesce_out: Vec<u8>,
    pub coalesce_err: Vec<String>,
    pub buffered_bytes: usize,
    pub in_flight_reserved: usize,
    pub active_flush_bytes: usize,
    pub peak_buffered_bytes: usize,
    pub pending_units: usize,
    pub parked_waiters: usize,
    pub flushing: bool,
    pub printed_any: bool,
    pub matched: bool,
    pub had_error: bool,
    pub flushes_done: usize,
    pub w0: WorkerSlotSnap,
    pub w1: WorkerSlotSnap,
    pub wake_tokens: u8,
    pub wake_closed: bool,
    pub flushed_seq: u16,
    pub flushed_len: u8,
    pub flushed_errs: u8,
}

// apps/bgrep/parallel_tests.blood:1044
#[derive(Clone, Debug, PartialEq)]
pub struct ReorderSinkSut {
    pub ws: WalkState,
    pub opts: Options,
    pub cfg: WalkRunCfg,
    pub w0: RealWorkerSlot,
    pub w1: RealWorkerSlot,
    pub wake_tokens: u8,
    pub wake_closed: bool,
    pub flushed_seq: u16,
    pub flushed_len: u8,
    pub flushed_errs: u8,
}

// apps/bgrep/parallel_tests.blood:1057
pub fn make_dummy_file_batch(mut order_pos: u32) -> FileBatch {
    let mut names: Bytes = Vec::<u8>::with_capacity(3);
    (names).push(b'f');
    (names).push(0u8);
    FileBatch {
        names: names.clone(),
        spans: vec![walk_RawDirItem {
            off: 0u32,
            len: 1u32,
            kind: std_sys_FileKind::File,
            hidden: false,
            ino: 0usize,
            meta: BulkMeta {
                present: false,
                size: 0,
                disk: 0,
                mtime_ns: 0,
                mode: 0,
            },
        }],
        order_pos: order_pos,
    }
}

// apps/bgrep/parallel_tests.blood:1068
pub fn unit_for_work_item(mut item: &WorkItem) -> u8 {
    match (*item).clone() {
        WorkItem::Dir { value: _ } => 0u8,
        WorkItem::Files { value: ft } => {
            if (ft.dir_id == 1u32) {
                1u8
            } else {
                ((ft.batch_idx + 2u32) as u8)
            }
        }
    }
}

// apps/bgrep/parallel_tests.blood:1075
pub fn pack_bytes_seq(mut data: &[u8]) -> (u16, u8) {
    let mut seq: u16 = 0u16;
    let mut len: u8 = 0u8;
    for i in 0..data.len() {
        let mut b: u8 = (data)[i];
        let mut d: u8 = if (b >= b'1') && (b <= b'4') {
            (b - b'0')
        } else {
            7u8
        };
        let (ns, nl) = seq_append_digit(seq, len, d);
        seq = ns;
        len = nl;
    }
    (seq, len)
}

// apps/bgrep/parallel_tests.blood:1088
pub fn observe_worker_slot(mut slot: &RealWorkerSlot) -> SinkWorkerObs {
    match (*slot).clone() {
        RealWorkerSlot::Idle => SinkWorkerObs::Idle,
        RealWorkerSlot::Parked => SinkWorkerObs::Parked,
        RealWorkerSlot::ExecDir { .. } => SinkWorkerObs::Exec {
            unit: 0u8,
            reserved: 0u8,
        },
        RealWorkerSlot::ExecFiles {
            dir_id: dir_id,
            batch_idx: batch_idx,
            reserved: reserved,
        } => {
            let mut u: u8 = if (dir_id == 1u32) {
                1u8
            } else {
                ((batch_idx + 2u32) as u8)
            };
            SinkWorkerObs::Exec {
                unit: u,
                reserved: (reserved as u8),
            }
        }
        RealWorkerSlot::Flushing {
            out_chunk: out_chunk,
            err_chunk: err_chunk,
        } => {
            let (cs, cb) = pack_bytes_seq(&((out_chunk).as_slice()));
            SinkWorkerObs::Flushing {
                chunk_bytes: cb,
                chunk_errs: ((err_chunk).len() as u8),
                chunk_seq: cs,
            }
        }
        RealWorkerSlot::Exited => SinkWorkerObs::Exited,
    }
}

// apps/bgrep/parallel_tests.blood:1105
pub fn ReorderSinkSut_fresh() -> ReorderSinkSut {
    let mut opts: Options = Options_new();
    opts.sort_mode = SortMode::Path;
    let mut cfg: WalkRunCfg = WalkRunCfg {
        color: false,
        sink_mode: SinkMode::Buffer,
        caps: ReorderCaps {
            soft_cap: (SPEC_SOFT_CAP as usize),
            hard_cap: (SPEC_HARD_CAP as usize),
            flush_bytes: (SPEC_FLUSH_BYTES as usize),
        },
        sub_batch_cap: 16,
        unit_reserve: 1,
        max_free_bufs: 4,
    };
    let mut ws: WalkState = WalkState {
        dirs: vec![new_dir_slot(0, 0, 0, ROOT_DFS_HI)],
        dig_bank: walk_DigBank_new(),
        work_heap: vec![],
        frontier: vec![FrontierFrame {
            dir_id: 0,
            step_idx: 0,
        }],
        coalesce_out: Vec::<u8>::new(),
        spare_out: Vec::<u8>::new(),
        free_bufs: vec![],
        coalesce_err: vec![],
        buffered_bytes: 0,
        in_flight_reserved: 0,
        active_flush_bytes: 0,
        peak_buffered_bytes: 0,
        pending_units: 0,
        parked_waiters: 0,
        flushing: false,
        printed_any: false,
        totals: Totals {
            searches: 0,
            matched_files: 0,
            bytes: 0,
            lines: 0,
            matches: 0,
            bytes_printed: 0,
            elapsed_ns: 0,
        },
        matched: false,
        had_error: false,
        epipe: false,
        write_errno: 0,
        flushes_done: 0,
        heap_scan_queue: vec![],
    };
    let mut subdirs: Vec<PendingChildDir> = vec![PendingChildDir {
        rel: path_bytes(b"d1"),
        path_cstr: walk_new_cstr("root/d1"),
        rel_off: 5u32,
        order_pos: 0u32,
    }];
    let mut batches: Vec<FileBatch> = vec![
        make_dummy_file_batch(1u32),
        make_dummy_file_batch(2u32),
        make_dummy_file_batch(3u32),
    ];
    publish_dir_plan(
        &mut (ws),
        0u32,
        0u32,
        Vec::<u8>::new(),
        walk_new_cstr("root"),
        5u32,
        walk_DirIgnore_root(false),
        vec![],
        vec![],
        subdirs.clone(),
        batches.clone(),
        4u32,
        None,
        false,
        &(opts),
        cfg.max_free_bufs,
    );
    ReorderSinkSut {
        ws: ws.clone(),
        opts: opts.clone(),
        cfg: cfg,
        w0: RealWorkerSlot::Idle,
        w1: RealWorkerSlot::Idle,
        wake_tokens: 0u8,
        wake_closed: false,
        flushed_seq: 0u16,
        flushed_len: 0u8,
        flushed_errs: 0u8,
    }
}

// apps/bgrep/parallel_tests.blood:1160
pub fn take_real_worker(mut sut: &mut ReorderSinkSut, mut w: u8) -> RealWorkerSlot {
    if (w == 0u8) {
        let mut prev: RealWorkerSlot = (*sut).w0.clone();
        (*sut).w0 = RealWorkerSlot::Idle;
        prev.clone()
    } else {
        let mut prev: RealWorkerSlot = (*sut).w1.clone();
        (*sut).w1 = RealWorkerSlot::Idle;
        prev.clone()
    }
}

// apps/bgrep/parallel_tests.blood:1172
pub fn put_real_worker(mut sut: &mut ReorderSinkSut, mut w: u8, mut slot: RealWorkerSlot) -> () {
    if (w == 0u8) {
        (*sut).w0 = slot.clone();
    } else {
        (*sut).w1 = slot.clone();
    };
}

// apps/bgrep/parallel_tests.blood:1176
pub fn apply_real_lease(mut sut: &mut ReorderSinkSut, mut w: u8, mut lease: FlushLease) -> () {
    if lease.close_wake {
        (*sut).wake_closed = true;
    } else if (lease.wake_n > 0) {
        (*sut).wake_tokens += (lease.wake_n as u8);
    };
    if lease.took {
        put_real_worker(
            &mut (*sut),
            w,
            RealWorkerSlot::Flushing {
                out_chunk: lease.out_chunk.clone(),
                err_chunk: lease.err_chunk.clone(),
            },
        );
    } else {
        put_real_worker(&mut (*sut), w, RealWorkerSlot::Idle);
    };
}

// apps/bgrep/parallel_tests.blood:1192
pub fn step_real_reorder_sut(
    mut sut: &mut ReorderSinkSut,
    mut a: ReorderAct,
) -> Result<(), verify_Refused> {
    Ok({
        match a {
            ReorderAct::IdleDone => {
                if !(((matches!((*sut).w0, RealWorkerSlot::Exited))
                    && (matches!((*sut).w1, RealWorkerSlot::Exited)))
                    && !((*sut).ws.flushing))
                {
                    return Err(verify_Refused);
                };
            }
            ReorderAct::Pop { w: w } => {
                let mut cur: RealWorkerSlot = take_real_worker(&mut (*sut), w);
                if !(matches!(cur, RealWorkerSlot::Idle)) {
                    put_real_worker(&mut (*sut), w, cur.clone());
                    return Err(verify_Refused);
                };
                match pop_work_item(
                    &mut ((*sut).ws),
                    (*sut).cfg,
                    PopCfg {
                        cancelled: false,
                        quiet: false,
                    },
                ) {
                    PopOutcome::Done => put_real_worker(&mut (*sut), w, RealWorkerSlot::Exited),
                    PopOutcome::Wait => put_real_worker(&mut (*sut), w, RealWorkerSlot::Parked),
                    PopOutcome::Work { item: item, .. } => match item.clone() {
                        WorkItem::Dir { value: dt } => put_real_worker(
                            &mut (*sut),
                            w,
                            RealWorkerSlot::ExecDir {
                                dir_id: dt.dir_id,
                                depth: dt.depth,
                            },
                        ),
                        WorkItem::Files { value: ft } => put_real_worker(
                            &mut (*sut),
                            w,
                            RealWorkerSlot::ExecFiles {
                                dir_id: ft.dir_id,
                                batch_idx: ft.batch_idx,
                                reserved: ft.reserved,
                            },
                        ),
                    },
                };
            }
            ReorderAct::RecvWake { w: w } => {
                let mut cur: RealWorkerSlot = take_real_worker(&mut (*sut), w);
                if !(matches!(cur, RealWorkerSlot::Parked)) {
                    put_real_worker(&mut (*sut), w, cur.clone());
                    return Err(verify_Refused);
                };
                if (*sut).wake_closed {
                    put_real_worker(&mut (*sut), w, RealWorkerSlot::Exited);
                } else if ((*sut).wake_tokens > 0u8) {
                    (*sut).wake_tokens -= 1u8;
                    put_real_worker(&mut (*sut), w, RealWorkerSlot::Idle);
                } else {
                    put_real_worker(&mut (*sut), w, RealWorkerSlot::Parked);
                    return Err(verify_Refused);
                };
            }
            ReorderAct::Complete { w: w } => {
                let mut cur: RealWorkerSlot = take_real_worker(&mut (*sut), w);
                match cur.clone() {
                    RealWorkerSlot::ExecDir {
                        dir_id: dir_id,
                        depth: depth,
                    } => {
                        let mut b1: Vec<FileBatch> = vec![make_dummy_file_batch(0u32)];
                        let mut errs: Vec<String> =
                            vec!["bgrep: root/d1: Permission denied".to_owned()];
                        publish_dir_plan(
                            &mut ((*sut).ws),
                            dir_id,
                            depth,
                            path_bytes(b"d1"),
                            walk_new_cstr("root/d1"),
                            5u32,
                            walk_DirIgnore_root(false),
                            vec![],
                            errs.clone(),
                            vec![],
                            b1.clone(),
                            1u32,
                            None,
                            true,
                            &((*sut).opts),
                            (*sut).cfg.max_free_bufs,
                        );
                        let mut lease: FlushLease =
                            claim_flush_and_wakes(&mut ((*sut).ws), &((*sut).opts), (*sut).cfg);
                        apply_real_lease(&mut (*sut), w, lease.clone());
                    }
                    RealWorkerSlot::ExecFiles {
                        dir_id: dir_id,
                        batch_idx: batch_idx,
                        reserved: reserved,
                    } => {
                        let mut u: u8 = if (dir_id == 1u32) {
                            1u8
                        } else {
                            ((batch_idx + 2u32) as u8)
                        };
                        let mut payload: Bytes = Vec::<u8>::with_capacity(1);
                        (payload).push((b'0' + u));
                        let mut bres: BatchResult = BatchResult {
                            out: payload.clone(),
                            errs: vec![],
                            totals: Totals {
                                searches: 1,
                                matched_files: 1,
                                bytes: 1,
                                lines: 1,
                                matches: 1,
                                bytes_printed: 0,
                                elapsed_ns: 0,
                            },
                            matched: true,
                            had_error: false,
                            starts_with_sep: false,
                            set_printed_any: true,
                        };
                        let mut lease: FlushLease = finish_batch_chunk_state(
                            &mut ((*sut).ws),
                            &((*sut).opts),
                            (*sut).cfg,
                            dir_id,
                            batch_idx,
                            bres.clone(),
                            true,
                            reserved,
                            None,
                        );
                        apply_real_lease(&mut (*sut), w, lease.clone());
                    }
                    other => {
                        put_real_worker(&mut (*sut), w, other.clone());
                        return Err(verify_Refused);
                    }
                };
            }
            ReorderAct::Flush { w: w } => {
                let mut cur: RealWorkerSlot = take_real_worker(&mut (*sut), w);
                match cur.clone() {
                    RealWorkerSlot::Flushing {
                        out_chunk: out_chunk,
                        err_chunk: err_chunk,
                    } => {
                        let (cs, cb) = pack_bytes_seq(&((out_chunk).as_slice()));
                        let (ns, nl) = seq_concat((*sut).flushed_seq, (*sut).flushed_len, cs, cb);
                        (*sut).flushed_seq = ns;
                        (*sut).flushed_len = nl;
                        (*sut).flushed_errs += ((err_chunk).len() as u8);
                        let mut recycled: Bytes = Vec::<u8>::with_capacity((out_chunk).capacity());
                        let mut lease: FlushLease = finish_flush_step_state(
                            &mut ((*sut).ws),
                            &((*sut).opts),
                            (*sut).cfg,
                            recycled.clone(),
                        );
                        apply_real_lease(&mut (*sut), w, lease.clone());
                    }
                    other => {
                        put_real_worker(&mut (*sut), w, other.clone());
                        return Err(verify_Refused);
                    }
                };
            }
        };
    })
}

// apps/bgrep/parallel_tests.blood:1291
pub fn vec_from_bytes_view(mut v: &[u8]) -> Vec<u8> {
    let mut out: Vec<u8> = Vec::<u8>::with_capacity(v.len());
    for i in 0..v.len() {
        (out).push((v)[i]);
    }
    out.clone()
}

// apps/bgrep/parallel_tests.blood:1297
pub fn bytes_from_vec(mut v: &[u8]) -> Bytes {
    let mut b: Bytes = Vec::<u8>::with_capacity(v.len());
    if (v.len() > 0) {
        (b).extend_from_slice(v);
    };
    b.clone()
}

// apps/bgrep/parallel_tests.blood:1303
pub fn save_worker_slot(mut slot: &RealWorkerSlot) -> WorkerSlotSnap {
    match (*slot).clone() {
        RealWorkerSlot::Idle => WorkerSlotSnap::Idle,
        RealWorkerSlot::Parked => WorkerSlotSnap::Parked,
        RealWorkerSlot::ExecDir {
            dir_id: dir_id,
            depth: depth,
        } => WorkerSlotSnap::ExecDir {
            dir_id: dir_id,
            depth: depth,
        },
        RealWorkerSlot::ExecFiles {
            dir_id: dir_id,
            batch_idx: batch_idx,
            reserved: reserved,
        } => WorkerSlotSnap::ExecFiles {
            dir_id: dir_id,
            batch_idx: batch_idx,
            reserved: reserved,
        },
        RealWorkerSlot::Flushing {
            out_chunk: out_chunk,
            err_chunk: err_chunk,
        } => WorkerSlotSnap::Flushing {
            out_bytes: vec_from_bytes_view(&((out_chunk).as_slice())),
            err_chunk: (err_chunk).clone(),
        },
        RealWorkerSlot::Exited => WorkerSlotSnap::Exited,
    }
}

// apps/bgrep/parallel_tests.blood:1317
pub fn restore_worker_slot(mut snap: &WorkerSlotSnap) -> RealWorkerSlot {
    match (*snap).clone() {
        WorkerSlotSnap::Idle => RealWorkerSlot::Idle,
        WorkerSlotSnap::Parked => RealWorkerSlot::Parked,
        WorkerSlotSnap::ExecDir {
            dir_id: dir_id,
            depth: depth,
        } => RealWorkerSlot::ExecDir {
            dir_id: dir_id,
            depth: depth,
        },
        WorkerSlotSnap::ExecFiles {
            dir_id: dir_id,
            batch_idx: batch_idx,
            reserved: reserved,
        } => RealWorkerSlot::ExecFiles {
            dir_id: dir_id,
            batch_idx: batch_idx,
            reserved: reserved,
        },
        WorkerSlotSnap::Flushing {
            out_bytes: out_bytes,
            err_chunk: err_chunk,
        } => RealWorkerSlot::Flushing {
            out_chunk: bytes_from_vec(&((out_bytes).as_slice())),
            err_chunk: (err_chunk).clone(),
        },
        WorkerSlotSnap::Exited => RealWorkerSlot::Exited,
    }
}

// apps/bgrep/parallel_tests.blood:1332
pub fn ReorderSinkSut_save(mut sut: &ReorderSinkSut) -> ReorderSnap {
    let mut dirs: Vec<DirSlotSnap> = Vec::<DirSlotSnap>::with_capacity(((*sut).ws.dirs).len());
    for di in 0..((*sut).ws.dirs).len() {
        let mut bs: Vec<Option<Vec<u8>>> =
            Vec::<Option<Vec<u8>>>::with_capacity(((((*sut).ws.dirs)[di]).batches).len());
        for bi in 0..((((*sut).ws.dirs)[di]).batches).len() {
            match ((((*sut).ws.dirs)[di]).batches)[bi].clone() {
                None => (bs).push(None),
                Some(br) => (bs).push(Some(vec_from_bytes_view(&((br.out).as_slice())))),
            };
        }
        (dirs).push(DirSlotSnap {
            dir_rel: path_lossy(&(((((*sut).ws.dirs)[di]).dir_rel).as_slice())),
            rel_off: (((*sut).ws.dirs)[di]).rel_off,
            parent_dir_id: (((*sut).ws.dirs)[di]).parent_dir_id,
            parent_step_idx: (((*sut).ws.dirs)[di]).parent_step_idx,
            dfs_lo: (((*sut).ws.dirs)[di]).dfs_lo,
            dfs_hi: (((*sut).ws.dirs)[di]).dfs_hi,
            listed: (((*sut).ws.dirs)[di]).listed,
            errors_emitted: (((*sut).ws.dirs)[di]).errors_emitted,
            walk_errors: ((((*sut).ws.dirs)[di]).walk_errors).clone(),
            plan: ((((*sut).ws.dirs)[di]).plan).clone(),
            batches: bs.clone(),
            batch_done: ((((*sut).ws.dirs)[di]).batch_done).clone(),
        });
    }
    let mut wh: Vec<WorkItemSnap> = Vec::<WorkItemSnap>::with_capacity(((*sut).ws.work_heap).len());
    for hi in 0..((*sut).ws.work_heap).len() {
        match ((*sut).ws.work_heap)[hi].clone() {
            WorkItem::Dir { value: dt } => (wh).push(WorkItemSnap::Dir {
                dir_id: dt.dir_id,
                dfs_key: dt.dfs_key,
                depth: dt.depth,
            }),
            WorkItem::Files { value: ft } => (wh).push(WorkItemSnap::Files {
                dir_id: ft.dir_id,
                dfs_key: ft.dfs_key,
                step_idx: ft.step_idx,
                batch_idx: ft.batch_idx,
                reserved: ft.reserved,
            }),
        };
    }
    ReorderSnap {
        dirs: dirs.clone(),
        work_heap: wh.clone(),
        frontier: ((*sut).ws.frontier).clone(),
        coalesce_out: vec_from_bytes_view(&(((*sut).ws.coalesce_out).as_slice())),
        coalesce_err: ((*sut).ws.coalesce_err).clone(),
        buffered_bytes: (*sut).ws.buffered_bytes,
        in_flight_reserved: (*sut).ws.in_flight_reserved,
        active_flush_bytes: (*sut).ws.active_flush_bytes,
        peak_buffered_bytes: (*sut).ws.peak_buffered_bytes,
        pending_units: (*sut).ws.pending_units,
        parked_waiters: (*sut).ws.parked_waiters,
        flushing: (*sut).ws.flushing,
        printed_any: (*sut).ws.printed_any,
        matched: (*sut).ws.matched,
        had_error: (*sut).ws.had_error,
        flushes_done: (*sut).ws.flushes_done,
        w0: save_worker_slot(&((*sut).w0)),
        w1: save_worker_slot(&((*sut).w1)),
        wake_tokens: (*sut).wake_tokens,
        wake_closed: (*sut).wake_closed,
        flushed_seq: (*sut).flushed_seq,
        flushed_len: (*sut).flushed_len,
        flushed_errs: (*sut).flushed_errs,
    }
}

// apps/bgrep/parallel_tests.blood:1394
pub fn ReorderSinkSut_restore(mut sut: &mut ReorderSinkSut, mut snap: ReorderSnap) -> () {
    let mut dirs: Vec<DirSlot> = Vec::<DirSlot>::with_capacity((snap.dirs).len());
    for di in 0..(snap.dirs).len() {
        let mut bs: Vec<Option<BatchResult>> =
            Vec::<Option<BatchResult>>::with_capacity((((snap.dirs)[di]).batches).len());
        for bi in 0..(((snap.dirs)[di]).batches).len() {
            match (((snap.dirs)[di]).batches)[bi].clone() {
                None => (bs).push(None),
                Some(bv) => (bs).push(Some(BatchResult {
                    out: bytes_from_vec(&((bv).as_slice())),
                    errs: vec![],
                    totals: Totals {
                        searches: 1,
                        matched_files: 1,
                        bytes: (bv).len(),
                        lines: 1,
                        matches: 1,
                        bytes_printed: 0,
                        elapsed_ns: 0,
                    },
                    matched: true,
                    had_error: false,
                    starts_with_sep: false,
                    set_printed_any: true,
                })),
            };
        }
        let mut cstr_b: Bytes =
            Vec::<u8>::with_capacity(((((snap.dirs)[di]).dir_rel).len() + 6usize));
        (cstr_b).extend_from_slice(("root").as_bytes());
        if ((((snap.dirs)[di]).dir_rel).len() > 0) {
            (cstr_b).push(b'/');
            (cstr_b).extend_from_slice((((snap.dirs)[di]).dir_rel).as_bytes());
        };
        (dirs).push(DirSlot {
            dir_rel: path_bytes((((snap.dirs)[di]).dir_rel).as_bytes()),
            dir_cstr: make_cstr_bytes(&((cstr_b).as_slice())),
            rel_off: ((snap.dirs)[di]).rel_off,
            parent_dir_id: ((snap.dirs)[di]).parent_dir_id,
            parent_step_idx: ((snap.dirs)[di]).parent_step_idx,
            dfs_lo: ((snap.dirs)[di]).dfs_lo,
            dfs_hi: ((snap.dirs)[di]).dfs_hi,
            listed: ((snap.dirs)[di]).listed,
            errors_emitted: ((snap.dirs)[di]).errors_emitted,
            walk_errors: (((snap.dirs)[di]).walk_errors).clone(),
            plan: (((snap.dirs)[di]).plan).clone(),
            batches: bs.clone(),
            batch_done: (((snap.dirs)[di]).batch_done).clone(),
        });
    }
    let mut wh: Vec<WorkItem> = Vec::<WorkItem>::with_capacity((snap.work_heap).len());
    for hi in 0..(snap.work_heap).len() {
        match (snap.work_heap)[hi] {
            WorkItemSnap::Dir {
                dir_id: dir_id,
                dfs_key: dfs_key,
                depth: depth,
            } => (wh).push(WorkItem::Dir {
                value: DirTask {
                    dir_id: dir_id,
                    dfs_key: dfs_key,
                    depth: depth,
                    rel: path_bytes(b"d1"),
                    path_cstr: walk_new_cstr("root/d1"),
                    rel_off: 5u32,
                    dig_id: 0usize,
                    ancestors: vec![],
                    inline_ok: false,
                },
            }),
            WorkItemSnap::Files {
                dir_id: dir_id,
                dfs_key: dfs_key,
                step_idx: step_idx,
                batch_idx: batch_idx,
                reserved: reserved,
            } => {
                let mut fb: FileBatch = make_dummy_file_batch(step_idx);
                (wh).push(WorkItem::Files {
                    value: FileTask {
                        dir_id: dir_id,
                        dfs_key: dfs_key,
                        step_idx: step_idx,
                        batch_idx: batch_idx,
                        at: 0u32,
                        names: fb.names.clone(),
                        spans: fb.spans.clone(),
                        reserved: reserved,
                        deferred_huge: false,
                    },
                });
            }
        };
    }
    (*sut).ws = WalkState {
        dirs: dirs.clone(),
        dig_bank: walk_DigBank_new(),
        work_heap: wh.clone(),
        frontier: (snap.frontier).clone(),
        coalesce_out: bytes_from_vec(&((snap.coalesce_out).as_slice())),
        spare_out: Vec::<u8>::new(),
        free_bufs: vec![],
        coalesce_err: (snap.coalesce_err).clone(),
        buffered_bytes: snap.buffered_bytes,
        in_flight_reserved: snap.in_flight_reserved,
        active_flush_bytes: snap.active_flush_bytes,
        peak_buffered_bytes: snap.peak_buffered_bytes,
        pending_units: snap.pending_units,
        parked_waiters: snap.parked_waiters,
        flushing: snap.flushing,
        printed_any: snap.printed_any,
        matched: snap.matched,
        had_error: snap.had_error,
        flushes_done: snap.flushes_done,
        totals: Totals {
            searches: 0,
            matched_files: 0,
            bytes: 0,
            lines: 0,
            matches: 0,
            bytes_printed: 0,
            elapsed_ns: 0,
        },
        epipe: false,
        write_errno: 0,
        heap_scan_queue: vec![],
    };
    (*sut).w0 = restore_worker_slot(&(snap.w0));
    (*sut).w1 = restore_worker_slot(&(snap.w1));
    (*sut).wake_tokens = snap.wake_tokens;
    (*sut).wake_closed = snap.wake_closed;
    (*sut).flushed_seq = snap.flushed_seq;
    (*sut).flushed_len = snap.flushed_len;
    (*sut).flushed_errs = snap.flushed_errs;
}

// apps/bgrep/parallel_tests.blood:1482
pub fn ReorderSinkSut_reset(mut sut: &mut ReorderSinkSut) -> () {
    (*sut) = ReorderSinkSut_fresh();
}

// apps/bgrep/parallel_tests.blood:1486
pub fn ReorderSinkSut_observe(mut sut: &ReorderSinkSut) -> ReorderSpecState {
    let mut heap_mask: u8 = 0u8;
    for i in 0..((*sut).ws.work_heap).len() {
        let mut u: u8 = unit_for_work_item(&(((*sut).ws.work_heap)[i]));
        heap_mask = (heap_mask | (1u8 << u));
    }
    let mut dir1_listed: bool = ((((*sut).ws.dirs).len() > 1) && (((*sut).ws.dirs)[1]).listed);
    let mut dir1_err_pending: bool = ((((((*sut).ws.dirs).len() > 1)
        && (((*sut).ws.dirs)[1]).listed)
        && !((((*sut).ws.dirs)[1]).errors_emitted))
        && (((((*sut).ws.dirs)[1]).walk_errors).len() > 0));
    let mut ready_mask: u8 = 0u8;
    if (((*sut).ws.dirs).len() > 1)
        && (((((*sut).ws.dirs)[1]).batch_done).len() > 0)
        && (matches!(((((*sut).ws.dirs)[1]).batches)[0], Some(_)))
    {
        ready_mask = (ready_mask | (1u8 << 1u8));
    };
    for bi in 0..((((*sut).ws.dirs)[0]).batches).len() {
        if let Some(_) = (((((*sut).ws.dirs)[0]).batches)[bi].clone()) {
            ready_mask = (ready_mask | (1u8 << ((bi + 2) as u8)));
        };
    }
    let mut frontier_pos: u8 = if (((*sut).ws.frontier).len() == 0) {
        5u8
    } else {
        let mut top: FrontierFrame = ((*sut).ws.frontier)[(((*sut).ws.frontier).len() - 1)];
        if (top.dir_id == 1u32) {
            if !(dir1_listed) {
                0u8
            } else if (top.step_idx == 0u32) {
                1u8
            } else {
                2u8
            }
        } else if (top.step_idx == 0u32) {
            0u8
        } else {
            ((top.step_idx + 1u32) as u8)
        }
    };
    let (c_seq, c_len) = pack_bytes_seq(&(((*sut).ws.coalesce_out).as_slice()));
    ReorderSpecState {
        w0: observe_worker_slot(&((*sut).w0)),
        w1: observe_worker_slot(&((*sut).w1)),
        heap_mask: heap_mask,
        dir1_listed: dir1_listed,
        dir1_err_pending: dir1_err_pending,
        ready_mask: ready_mask,
        frontier_pos: frontier_pos,
        buffered_bytes: ((*sut).ws.buffered_bytes as u8),
        in_flight_reserved: ((*sut).ws.in_flight_reserved as u8),
        coalesce_bytes: c_len,
        coalesce_seq: c_seq,
        coalesce_errs: (((*sut).ws.coalesce_err).len() as u8),
        active_flush_bytes: ((*sut).ws.active_flush_bytes as u8),
        flushing: (*sut).ws.flushing,
        pending_units: ((*sut).ws.pending_units as u8),
        parked_waiters: ((*sut).ws.parked_waiters as u8),
        wake_tokens: (*sut).wake_tokens,
        wake_closed: (*sut).wake_closed,
        had_error: (*sut).ws.had_error,
        flushed_seq: (*sut).flushed_seq,
        flushed_len: (*sut).flushed_len,
        flushed_errs: (*sut).flushed_errs,
    }
}

// apps/bgrep/parallel_tests.blood:1542
pub fn ReorderSinkSut_apply(
    mut sut: &mut ReorderSinkSut,
    mut a: ReorderAct,
) -> Result<(), verify_Refused> {
    Ok({
        (step_real_reorder_sut(&mut (*sut), a))?;
    })
}

// apps/bgrep/parallel_tests.blood:1547
pub fn deadlock_all_opts(mut name: &str) -> verify_ExploreOptions {
    verify_ExploreOptions {
        name: (name).to_owned(),
        deadlock: true,
    }
}

// apps/bgrep/parallel_tests.blood:1551
/// bgrep par protocol: exhaustive unfolded BFS safety, deadlock freedom, LTL liveness, genuine WalkState SUT refinement, and statechart proof
#[test]
fn test_parallel_tests_1551() -> Result<(), TestError> {
    let mut par = verify_spec(BgrepParSpec {
        sort_mode: None,
        fault: ParFault::None,
        allow_epipe: false,
    });
    let mut found = (par).try_explore(deadlock_all_opts("bgrep_par"));
    assert!(match found.verdict {
        verify_Proof::Proved {
            stats:
                verify_ProofStats::Graph {
                    states: states,
                    edges: edges,
                    depth: depth,
                    ..
                },
        } => {
            (((states >= 200) && (edges >= 400)) && (depth >= 10u32))
        }
        _ => {
            false
        }
    });
    (par).liveness(found.space, "bgrep_par");
    let mut folded = ((par).fold()).try_explore(deadlock_all_opts("bgrep_par_folded"));
    assert!(match folded.verdict {
        verify_Proof::Proved {
            stats: verify_ProofStats::Graph { folded: n_fold, .. },
        } => {
            (n_fold > 0)
        }
        _ => {
            false
        }
    });
    let mut sorted_spec: BgrepParSpec = BgrepParSpec {
        sort_mode: Some(true),
        fault: ParFault::None,
        allow_epipe: false,
    };
    let mut sorted_found =
        (verify_spec(sorted_spec)).try_explore(deadlock_all_opts("bgrep_par_sorted"));
    assert!(matches!(sorted_found.verdict, verify_Proof::Proved { .. }));
    let mut sink_spec: ReorderSinkSpec = ReorderSinkSpec {};
    let mut sink_found =
        (verify_spec(sink_spec)).try_explore(deadlock_all_opts("bgrep_reorder_sink"));
    assert!(match sink_found.verdict {
        verify_Proof::Proved {
            stats:
                verify_ProofStats::Graph {
                    states: states,
                    edges: edges,
                    ..
                },
        } => {
            ((states >= 80) && (edges >= 150))
        }
        _ => {
            false
        }
    });
    let mut sut: ReorderSinkSut = ReorderSinkSut_fresh();
    (verify_spec(sink_spec)).refine(
        sink_found.space,
        sut.clone(),
        "bgrep_reorder_sink_sut",
        |st| st,
    );
    let mut chart: String =
        verify_Spec_render_statechart(sorted_spec, "bgrep_par_sorted".to_owned(), sorted_found);
    assert!((chart).contains("%% verdict: PROVED bgrep_par_sorted"));
    assert!((chart).contains("[*] --> Idle\n"));
    assert!((chart).contains("Exited --> [*]"));
    Ok(())
}

// apps/bgrep/parallel_tests.blood:1592
/// bgrep par fail-first mutation gate: all 6 protocol mutants (flush=0, --sort=none errors, --sort=none pipe flood, hard-cap frontier gate, FD-across-wait, lost wake) are caught
#[test]
fn test_parallel_tests_1592() -> Result<(), TestError> {
    let mut opts: verify_ExploreOptions = deadlock_all_opts("bgrep_par");
    let mut checks: Vec<verify_BreakVerdict> = vec![
        verify_breaks(
            "flush_bytes_zero".to_owned(),
            ((verify_spec(BgrepParSpec {
                sort_mode: Some(true),
                fault: ParFault::FlushBytesZero,
                allow_epipe: false,
            }))
            .try_explore(opts.clone()))
            .verdict,
            Some("state".to_owned()),
            Some(verify_FailureKind::Deadlock),
        ),
        verify_breaks(
            "sort_none_drop_walk_errors".to_owned(),
            ((verify_spec(BgrepParSpec {
                sort_mode: Some(false),
                fault: ParFault::SortNoneDropWalkErrors,
                allow_epipe: false,
            }))
            .try_explore(opts.clone()))
            .verdict,
            Some("errors".to_owned()),
            Some(verify_FailureKind::Custom {
                value: "exit_code_2".to_owned(),
            }),
        ),
        verify_breaks(
            "sort_none_unbounded_pipe".to_owned(),
            ((verify_spec(BgrepParSpec {
                sort_mode: Some(false),
                fault: ParFault::SortNoneUnboundedPipe,
                allow_epipe: false,
            }))
            .try_explore(opts.clone()))
            .verdict,
            Some("reorder".to_owned()),
            Some(verify_FailureKind::Custom {
                value: "hard_memory_bound".to_owned(),
            }),
        ),
        verify_breaks(
            "gate_exact_frontier_on_hard_cap".to_owned(),
            ((verify_spec(BgrepParSpec {
                sort_mode: Some(true),
                fault: ParFault::GateExactFrontierOnHardCap,
                allow_epipe: false,
            }))
            .try_explore(opts.clone()))
            .verdict,
            Some("state".to_owned()),
            Some(verify_FailureKind::Deadlock),
        ),
        verify_breaks(
            "hold_fd_across_reorder_wait".to_owned(),
            ((verify_spec(BgrepParSpec {
                sort_mode: Some(true),
                fault: ParFault::HoldFdAcrossReorderWait,
                allow_epipe: false,
            }))
            .try_explore(opts.clone()))
            .verdict,
            Some("state".to_owned()),
            Some(verify_FailureKind::Deadlock),
        ),
        verify_breaks(
            "drop_wake_token_on_steal".to_owned(),
            ((verify_spec(BgrepParSpec {
                sort_mode: Some(true),
                fault: ParFault::DropWakeTokenOnSteal,
                allow_epipe: false,
            }))
            .try_explore(opts.clone()))
            .verdict,
            Some("wake".to_owned()),
            Some(verify_FailureKind::Custom {
                value: "no_lost_wake".to_owned(),
            }),
        ),
    ];
    assert!((verify_all_break(checks.clone()) == Ok(6)));
    Ok(())
}

// apps/bgrep/parallel_tests.blood:1609
/// bgrep par seeded schedule campaign preserves safety and DFS order on every seed
#[test]
fn test_parallel_tests_1609() -> Result<(), TestError> {
    for seed in 0..8usize {
        let mut spec: BgrepParSpec = BgrepParSpec {
            sort_mode: None,
            fault: ParFault::None,
            allow_epipe: false,
        };
        let mut trials: usize = 16usize;
        (verify_spec(spec)).campaign(Campaign {
            name: "bgrep_par_sim".to_owned(),
            seed: (seed.wrapping_mul(trials)).wrapping_add(1usize),
            trials: trials,
            max_steps: 24,
            shrink_replays: 16,
        });
    }
    Ok(())
}

// apps/bgrep/parallel_tests.blood:1621
/// bgrep par EPIPE cancellation under --sort path: exhaustive BFS deadlock freedom, LTL liveness, and fail-first mutant
#[test]
fn test_parallel_tests_1621() -> Result<(), TestError> {
    let mut epipe = verify_spec(BgrepParSpec {
        sort_mode: Some(true),
        fault: ParFault::None,
        allow_epipe: true,
    });
    let mut opts: verify_ExploreOptions = deadlock_all_opts("bgrep_par_epipe_sorted");
    let mut found = (epipe).try_explore(opts.clone());
    assert!(match found.verdict {
        verify_Proof::Proved {
            stats:
                verify_ProofStats::Graph {
                    states: states,
                    edges: edges,
                    ..
                },
        } => {
            ((states >= 200) && (edges >= 400))
        }
        _ => {
            false
        }
    });
    (epipe).liveness(found.space, "bgrep_par_epipe_sorted");
    let mut mutant: verify_BreakVerdict = verify_breaks(
        "epipe_forget_wake_close".to_owned(),
        ((verify_spec(BgrepParSpec {
            sort_mode: Some(true),
            fault: ParFault::EpipeForgetWakeClose,
            allow_epipe: true,
        }))
        .try_explore(opts.clone()))
        .verdict,
        Some("state".to_owned()),
        Some(verify_FailureKind::Deadlock),
    );
    assert!((verify_all_break([mutant.clone()]) == Ok(1)));
    Ok(())
}

// apps/bgrep/parallel_tests.blood:1636
/// bgrep worker sizing cap, explicit -j honor, and scratch/dir buffer shrinking bounds
#[test]
fn test_parallel_tests_1636() -> Result<(), TestError> {
    assert!((PAR_AUTO_MAX_WORKERS == 16));
    {
        let _layers = layer("std.os.Libc");
        {
            let mut cpus: usize = std_os_cpu_count();
            let mut max_auto: usize = if (cpus <= 1) {
                1
            } else if (cpus > PAR_AUTO_MAX_WORKERS) {
                PAR_AUTO_MAX_WORKERS
            } else {
                cpus
            };
            let mut auto_w: usize = par_threads(0);
            assert!(((auto_w >= 1) && (auto_w <= max_auto)));
            assert!((par_threads(1) == 1));
            assert!((par_threads(7) == 7));
            assert!((par_threads(16) == 16));
            assert!((par_threads((PAR_MAX_WORKERS + 10)) == PAR_MAX_WORKERS));
        }
    };
    let mut warm: Bytes = Vec::<u8>::with_capacity(WALKED_WHOLE_MAX);
    let mut warm_cap: usize = (warm).capacity();
    shrink_scratch_if_large(&mut (warm));
    assert!(((warm).capacity() == warm_cap));
    let mut bloated: Bytes = Vec::<u8>::with_capacity((WALKED_WHOLE_MAX + 8192));
    assert!(((bloated).capacity() > WALKED_WHOLE_MAX));
    shrink_scratch_if_large(&mut (bloated));
    assert!((((bloated).capacity() >= READ_BLOCK) && ((bloated).capacity() <= WALKED_WHOLE_MAX)));
    let mut d_ok: Bytes = Vec::<u8>::with_capacity(WALKED_WHOLE_MAX);
    let mut d_cap: usize = (d_ok).capacity();
    shrink_dir_buf_if_large(&mut (d_ok));
    assert!(((d_ok).capacity() == d_cap));
    let mut d_big: Bytes = Vec::<u8>::with_capacity((WALKED_WHOLE_MAX + 4096));
    assert!(((d_big).capacity() > WALKED_WHOLE_MAX));
    shrink_dir_buf_if_large(&mut (d_big));
    assert!(((d_big).capacity() == 0));
    Ok(())
}

// apps/bgrep/parallel_tests.blood:1674
/// parse_argv accepts -j / --threads / -H forms and rejects invalid values
#[test]
fn test_parallel_tests_1674() -> Result<(), TestError> {
    assert!((((argv_opts(&(["needle".to_owned()])))?).threads == 0));
    assert!(
        (((argv_opts(&(["-j".to_owned(), "0".to_owned(), "needle".to_owned()])))?).threads == 0)
    );
    assert!((((argv_opts(&(["-j0".to_owned(), "needle".to_owned()])))?).threads == 0));
    assert!(
        (((argv_opts(&(["-j".to_owned(), "1".to_owned(), "needle".to_owned()])))?).threads == 1)
    );
    assert!((((argv_opts(&(["-j1".to_owned(), "needle".to_owned()])))?).threads == 1));
    assert!(
        (((argv_opts(&(["-j".to_owned(), "4".to_owned(), "needle".to_owned()])))?).threads == 4)
    );
    assert!((((argv_opts(&(["-j8".to_owned(), "needle".to_owned()])))?).threads == 8));
    assert!(
        (((argv_opts(&(["--threads".to_owned(), "2".to_owned(), "needle".to_owned()])))?).threads
            == 2)
    );
    assert!((((argv_opts(&(["--threads=16".to_owned(), "needle".to_owned()])))?).threads == 16));
    assert!(
        (((argv_opts(
            &([
                "-H".to_owned(),
                "-j".to_owned(),
                "2".to_owned(),
                "needle".to_owned()
            ])
        ))?)
        .threads
            == 2)
    );
    assert!(parse_fails(&(vec!["-j".to_owned()])));
    assert!(parse_fails(&(vec!["--threads".to_owned()])));
    assert!(parse_fails(
        &(vec!["-j".to_owned(), "abc".to_owned(), "needle".to_owned()])
    ));
    assert!(parse_fails(
        &(vec!["-j".to_owned(), "-1".to_owned(), "needle".to_owned()])
    ));
    assert!(parse_fails(
        &(vec!["-j".to_owned(), "".to_owned(), "needle".to_owned()])
    ));
    assert!(parse_fails(
        &(vec!["--threads=".to_owned(), "needle".to_owned()])
    ));
    assert!(parse_fails(
        &(vec!["--threads=xyz".to_owned(), "needle".to_owned()])
    ));
    assert!(parse_fails(
        &(vec!["-jabc".to_owned(), "needle".to_owned()])
    ));
    Ok(())
}

// apps/bgrep/parallel_tests.blood:1695
/// par_threads resolves auto, single-thread, explicit, and clamped worker counts
#[test]
fn test_parallel_tests_1695() -> Result<(), TestError> {
    {
        let _layers = layer("std.os.Libc");
        {
            assert!((par_threads(1) == 1));
            assert!((par_threads(2) == 2));
            assert!((par_threads(4) == 4));
            assert!((par_threads(8) == 8));
            assert!((par_threads(32) == 32));
            assert!((par_threads(9999) == PAR_MAX_WORKERS));
            let mut auto_w: usize = par_threads(0);
            assert!(((auto_w >= 1) && (auto_w <= PAR_AUTO_MAX_WORKERS)));
        }
    };
    Ok(())
}

// apps/bgrep/parallel_tests.blood:1708
/// parallel DirFd multi-file search matches sequential byte-for-byte across -j 1, 2, 4, 8
#[test]
fn test_parallel_tests_1708() -> Result<(), TestError> {
    {
        let _layers = layer(
            "walk.DarwinBulkSys,std.sys.SystemProcess,std.sys.SystemFs,std.os.Libc,FakePipe,std.tasks.Tasks.Deterministic",
        );
        {
            let mut root: String = (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_par".to_owned()))?;
            defer!(t_cleanup(&(root)));
            let mut sub: String = std_path_join(&(root), "sub");
            let mut deep: String = std_path_join(&(sub), "nested");
            (std_sys_Fs_make_dir_all(&(deep)))?;
            for i in 0..24 {
                let mut name: String = if (i < 10) {
                    format!("f0{}.txt", i)
                } else {
                    format!("f{}.txt", i)
                };
                let mut p: String = if ((i % 5) == 0) {
                    std_path_join(&(deep), &(name))
                } else if ((i % 3) == 0) {
                    std_path_join(&(sub), &(name))
                } else {
                    std_path_join(&(root), &(name))
                };
                if (i == 5) {
                    (std_sys_Fs_write(&(p), &(("").as_bytes().to_vec())))?;
                } else if (i == 11) {
                    let mut bin: Vec<u8> = ("fn alpha Option warning\n").as_bytes().to_vec();
                    (bin)[4] = 0u8;
                    (std_sys_Fs_write(&(p), &(bin)))?;
                } else if (i == 17) {
                    (std_sys_Fs_write(
                        &(p),
                        &(("header\r\nOption foo OptionBox\r\nfn helper_17(x) alpha")
                            .as_bytes()
                            .to_vec()),
                    ))?;
                } else if ((i % 4) == 0) {
                    (std_sys_Fs_write(
                        &(p),
                        &((format!("nothing interesting here\nplain line {}\n", i))
                            .as_bytes()
                            .to_vec()),
                    ))?;
                } else {
                    let mut extra: String = if ((i % 2) == 0) {
                        "WARNING Beta delta\n".to_owned()
                    } else {
                        format!("warning gamma fn bar_{}()\n", i)
                    };
                    (std_sys_Fs_write(
                        &(p),
                        &((format!(
                            "top {}\nOption one OptionTwo Option\nmid {}\n{}tail {}\n",
                            i, i, extra, i
                        ))
                        .as_bytes()
                        .to_vec()),
                    ))?;
                };
            }
            assert!((par_parity_ok(&(root), &(vec!["Option".to_owned()])))?);
            assert!((par_parity_ok(&(root), &(vec!["-c".to_owned(), "Option".to_owned()])))?);
            assert!((par_parity_ok(&(root), &(vec!["-l".to_owned(), "Option".to_owned()])))?);
            assert!((par_parity_ok(&(root), &(vec!["-o".to_owned(), "Option".to_owned()])))?);
            assert!(
                (par_parity_ok(
                    &(root),
                    &(vec!["-o".to_owned(), "-c".to_owned(), "Option".to_owned()])
                ))?
            );
            assert!((par_parity_ok(&(root), &(vec!["-w".to_owned(), "Option".to_owned()])))?);
            assert!(
                (par_parity_ok(
                    &(root),
                    &(vec!["-w".to_owned(), "-c".to_owned(), "Option".to_owned()])
                ))?
            );
            assert!(
                (par_parity_ok(
                    &(root),
                    &(vec!["-w".to_owned(), "-l".to_owned(), "Option".to_owned()])
                ))?
            );
            assert!(
                (par_parity_ok(
                    &(root),
                    &(vec!["-w".to_owned(), "-o".to_owned(), "Option".to_owned()])
                ))?
            );
            assert!(
                (par_parity_ok(
                    &(root),
                    &(vec!["-w".to_owned(), "-q".to_owned(), "Option".to_owned()])
                ))?
            );
            assert!(
                (par_parity_ok(
                    &(root),
                    &(vec!["-w".to_owned(), "-q".to_owned(), "NoSuchWord999".to_owned()])
                ))?
            );
            assert!((par_parity_ok(&(root), &(vec!["-v".to_owned(), "Option".to_owned()])))?);
            assert!((par_parity_ok(&(root), &(vec!["-i".to_owned(), "warning".to_owned()])))?);
            assert!((par_parity_ok(&(root), &(vec!["-S".to_owned(), "warning".to_owned()])))?);
            assert!((par_parity_ok(&(root), &(vec!["-S".to_owned(), "WARNING".to_owned()])))?);
            assert!((par_parity_ok(&(root), &(vec!["-F".to_owned(), "fn bar_".to_owned()])))?);
            assert!(
                (par_parity_ok(
                    &(root),
                    &(vec!["-C".to_owned(), "1".to_owned(), "Option".to_owned()])
                ))?
            );
            assert!(
                (par_parity_ok(
                    &(root),
                    &(vec!["-m".to_owned(), "1".to_owned(), "Option".to_owned()])
                ))?
            );
            assert!(
                (par_parity_ok(
                    &(root),
                    &(vec!["--color=always".to_owned(), "Option".to_owned()])
                ))?
            );
            assert!((par_parity_ok(&(root), &(vec!["--json".to_owned(), "Option".to_owned()])))?);
            assert!(
                (par_parity_ok(
                    &(root),
                    &(vec!["--heading".to_owned(), "Option".to_owned()])
                ))?
            );
            assert!(
                (par_parity_ok(
                    &(root),
                    &(vec![
                        "--heading".to_owned(),
                        "-C".to_owned(),
                        "1".to_owned(),
                        "Option".to_owned()
                    ])
                ))?
            );
            assert!(
                (par_parity_ok(
                    &(root),
                    &(vec!["--count-matches".to_owned(), "Option".to_owned()])
                ))?
            );
            assert!(
                (par_parity_ok(
                    &(root),
                    &(vec!["--files-without-match".to_owned(), "Option".to_owned()])
                ))?
            );
            assert!(
                (par_parity_ok(
                    &(root),
                    &(vec!["-r".to_owned(), "[$0]".to_owned(), "Option".to_owned()])
                ))?
            );
            assert!((par_parity_ok(&(root), &(vec!["fn [a-z0-9_]+\\(".to_owned()])))?);
            assert!((par_parity_ok(&(root), &(vec!["alpha|beta|gamma|delta".to_owned()])))?);
            assert!((par_parity_ok(&(root), &(vec!["-q".to_owned(), "gamma".to_owned()])))?);
            assert!(
                (par_parity_ok(
                    &(root),
                    &(vec!["-q".to_owned(), "definitely_absent_token".to_owned()])
                ))?
            );
        }
    };
    Ok(())
}

// apps/bgrep/parallel_tests.blood:1771
/// parallel single-file window scan matches sequential across -j 1, 2, 4, 8 and dense render wave
#[test]
fn test_parallel_tests_1771() -> Result<(), TestError> {
    {
        let _layers = layer("std.tasks.Tasks.Deterministic");
        {
            let mut buf: Bytes = Vec::<u8>::with_capacity(65536);
            for i in 0..1300 {
                if ((i % 7) == 0) {
                    (buf).extend_from_slice(
                        (format!("line {}: Option OptionBox WARN fn work_{}()\n", i, i)).as_bytes(),
                    );
                } else if (i == 1299) {
                    (buf).extend_from_slice(("line 1299: final Option without newline").as_bytes());
                } else {
                    (buf).extend_from_slice(
                        (format!("line {}: plain payload alpha {}\n", i, i)).as_bytes(),
                    );
                };
            }
            let mut data: &[u8] = (buf).as_slice();
            let mut cases: Vec<Vec<String>> = vec![
                vec!["Option".to_owned()],
                vec!["-w".to_owned(), "Option".to_owned()],
                vec!["-w".to_owned(), "-c".to_owned(), "Option".to_owned()],
                vec!["-w".to_owned(), "-l".to_owned(), "Option".to_owned()],
                vec!["-w".to_owned(), "-o".to_owned(), "Option".to_owned()],
                vec!["-w".to_owned(), "-q".to_owned(), "Option".to_owned()],
                vec!["-i".to_owned(), "warn".to_owned()],
                vec!["-v".to_owned(), "Option".to_owned()],
                vec!["--color=always".to_owned(), "Option".to_owned()],
                vec!["--json".to_owned(), "Option".to_owned()],
                vec!["--json".to_owned(), "-c".to_owned(), "Option".to_owned()],
                vec!["--json".to_owned(), "-l".to_owned(), "Option".to_owned()],
                vec!["fn [a-z0-9_]+\\(".to_owned()],
                vec!["line".to_owned()],
                vec!["--json".to_owned(), "line".to_owned()],
                vec!["-o".to_owned(), "line".to_owned()],
            ];
            for ci in 0..(cases).len() {
                let mut opts: Options = (parse_argv(&(((cases)[ci]).as_slice())))?;
                let mut color: bool = matches!(opts.color, std_sys_ColorMode::Always);
                let (st1, o1): (StreamState, String) = (window_out_for(data, &(opts), color, 1))?;
                if opts.json && !(opts.quiet) {
                    assert!(valid_json_stream(&(o1)));
                };
                let mut widths: [usize; 3] = [2, 4, 8];
                for wi in 0..3 {
                    let (stw, ow): (StreamState, String) =
                        (window_out_for(data, &(opts), color, (widths)[wi]))?;
                    assert!((ow == o1));
                    assert!((stw.matched_lines == st1.matched_lines));
                    assert!((stw.matches == st1.matches));
                    assert!((stw.base == st1.base));
                    if !((opts.quiet || (matches!(opts.mode, Mode::List)))
                        || (matches!(opts.mode, Mode::Count)))
                    {
                        assert!((stw.line_no == st1.line_no));
                    };
                }
            }
            let mut single: Vec<u8> = ("one_giant_unbroken_line_without_newline")
                .as_bytes()
                .to_vec();
            let mut ranges: Vec<SliceRange> = split_line_slices(&((single).as_slice()), 8);
            assert!(
                ((((ranges).len() == 1) && (((ranges)[0]).start == 0))
                    && (((ranges)[0]).end == (single).len()))
            );
        }
    };
    Ok(())
}

// apps/bgrep/parallel_tests.blood:1831
/// par_search_dir closes all DirFd and file descriptors when stdout flush fails
#[test]
fn test_parallel_tests_1831() -> Result<(), TestError> {
    if (std_os_target_os() == 2u8) {
        return Ok(());
    };
    {
        let _layers = layer(
            "walk.DarwinBulkSys,std.sys.SystemFs,std.os.Libc,FakePipe,std.tasks.Tasks.Deterministic",
        );
        {
            let mut root: String = (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_fd".to_owned()))?;
            defer!(t_cleanup(&(root)));
            let mut match_path: String = std_path_join(&(root), "a_hit.txt");
            (std_sys_Fs_write(&(match_path), &(("Option pending\n").as_bytes().to_vec())))?;
            let mut huge_path: String = std_path_join(&(root), "b_huge.txt");
            let mut big: Vec<u8> = vec![97u8; (HUGE + 64)];
            (std_sys_Fs_write(&(huge_path), &(big)))?;
            let mut argv: Vec<String> = vec!["Option".to_owned()];
            let mut opts: Options = (parse_argv(&((argv).as_slice())))?;
            let mut e: Engine = (Engine_new(&(opts)))?;
            let mut totals: Totals = Totals {
                searches: 0,
                matched_files: 0,
                bytes: 0,
                lines: 0,
                matches: 0,
                bytes_printed: 0,
                elapsed_ns: 0,
            };
            let mut sink: Bytes = Vec::<u8>::new();
            let mut ctx: Ctx = Ctx_new(0, 0);
            let mut saved: i32 = (std_os_Libc_fcntl(1, 0, 10))?;
            // Atomically redirect stdout using dup2, keeping the test process descriptor valid.
            let ro_file = std_os_open("/dev/null".into(), 0, 0)?;
            rustix::stdio::dup2_stdout(&*ro_file.0)?;
            drop(ro_file);
            let ro = std::io::stdout().as_raw_fd();
            let mut probe_before: i32 = (std_os_Libc_open("/dev/null".to_owned(), 0, 0u32))?;
            std_os_close_quiet(std_os_from_raw(probe_before));
            let mut failed: bool = match (|| -> Result<_, Errno> {
                Ok({
                    let mut _out: ParDirOutcome = (par_search_dir(
                        (root).as_bytes(),
                        RootPrefix::Keep,
                        &(None),
                        &([]),
                        &(opts),
                        &(e),
                        false,
                        4,
                        SinkMode::Flush,
                        &mut (totals),
                        &mut (sink),
                        &mut (ctx),
                    ))?;
                    false
                })
            })() {
                Ok(value) => value,
                Err(Errno { .. }) => true,
            };
            let mut probe_after: i32 = (std_os_Libc_open("/dev/null".to_owned(), 0, 0u32))?;
            std_os_close_quiet(std_os_from_raw(probe_after));
            // dup2 replaces the read-only descriptor below.
            let mut restored: i32 = (std_os_Libc_fcntl(saved, 0, 1))?;
            std_os_close_quiet(std_os_from_raw(saved));
            assert!(((ro == 1) && (restored == 1)));
            assert!(failed);
            assert!((probe_after == probe_before));
        }
    };
    Ok(())
}

// apps/bgrep/parallel_tests.blood:1871
/// huge_search_par matches -j 1 byte-for-byte on >= 8 MiB file including --json -c
#[test]
fn test_parallel_tests_1871() -> Result<(), TestError> {
    {
        let _layers = layer("std.sys.SystemFs,std.os.Libc,std.tasks.Tasks.Deterministic");
        {
            let mut root: String =
                (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_huge".to_owned()))?;
            defer!(t_cleanup(&(root)));
            let mut path: String = std_path_join(&(root), "big.log");
            let mut big: Bytes = Vec::<u8>::with_capacity((PAR_HUGE_MIN + 262144));
            let mut pad: String =
                "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef\n".to_owned();
            let mut i: usize = 0;
            while ((big).len() < (PAR_HUGE_MIN + 65536)) {
                if ((i % 8192) == 0) {
                    (big).extend_from_slice(
                        (format!("hit {} Option alpha Option\r\n", i)).as_bytes(),
                    );
                } else {
                    (big).extend_from_slice((pad).as_bytes());
                };
                i = (i + 1);
            }
            (big).extend_from_slice(("tail Option without newline").as_bytes());
            let mut wf: std_os_Fd = (std_sys_Fs_open(&(path), std_sys_OpenHow::Truncate))?;
            defer!(std_sys_close_quiet(wf.clone()));
            (std_sys_Fs_write_all(wf.clone(), (big).as_slice()))?;
            let mut cases: Vec<Vec<String>> = vec![
                vec!["Option".to_owned()],
                vec!["-c".to_owned(), "Option".to_owned()],
                vec!["-l".to_owned(), "Option".to_owned()],
                vec!["--json".to_owned(), "Option".to_owned()],
                vec!["-c".to_owned(), "--json".to_owned(), "Option".to_owned()],
                vec!["-l".to_owned(), "--json".to_owned(), "Option".to_owned()],
                vec!["[0-9]{4} Option".to_owned()],
            ];
            for ci in 0..(cases).len() {
                let (h1, o1): (FileHit, String) =
                    (huge_file_run(&(path), &(((cases)[ci]).clone()), 1))?;
                let (h4, o4): (FileHit, String) =
                    (huge_file_run(&(path), &(((cases)[ci]).clone()), 4))?;
                assert!((h4.matched == h1.matched));
                assert!((h4.matched_lines == h1.matched_lines));
                assert!((h4.matches == h1.matches));
                assert!((h4.searched == h1.searched));
                let mut case_opts: Options = (parse_argv(&(((cases)[ci]).as_slice())))?;
                if case_opts.json {
                    assert!(((strip_json_elapsed(&(o4)))? == (strip_json_elapsed(&(o1)))?));
                    assert!(valid_json_stream(&(o1)));
                } else {
                    assert!((o4 == o1));
                };
            }
            let (hj, oj): (FileHit, String) = (huge_file_run(
                &(path),
                &(vec!["--json".to_owned(), "Option".to_owned()]),
                1,
            ))?;
            let (hc, oc): (FileHit, String) = (huge_file_run(
                &(path),
                &(vec!["-c".to_owned(), "--json".to_owned(), "Option".to_owned()]),
                1,
            ))?;
            let (hl, ol): (FileHit, String) = (huge_file_run(
                &(path),
                &(vec!["-l".to_owned(), "--json".to_owned(), "Option".to_owned()]),
                1,
            ))?;
            assert!(
                ((hc.matched_lines == hj.matched_lines)
                    && ((strip_json_elapsed(&(oc)))? == (strip_json_elapsed(&(oj)))?))
            );
            assert!(
                ((hl.matched_lines == hj.matched_lines)
                    && ((strip_json_elapsed(&(ol)))? == (strip_json_elapsed(&(oj)))?))
            );
        }
    };
    Ok(())
}

// apps/bgrep/parallel_tests.blood:1924
/// multiline summary, direct plain blocks, huge mmap, and -P capture elision
#[test]
fn test_parallel_tests_1924() -> Result<(), TestError> {
    let mut ml_doc: String =
        "alpha\n  detail: beta\nskip\nalpha\n  detaildetail: beta\nalpha\n  detail: gamma\n"
            .to_owned();
    assert!(
        ((whole_out(
            &(ml_doc),
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-U".to_owned(),
                    "-P".to_owned(),
                    "-c".to_owned(),
                    "(alpha)\\n  (detail)+: (?=beta)".to_owned()
                ])
            ))?)
        ))? == "2\n")
    );
    assert!(
        ((whole_out(
            &(ml_doc),
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-U".to_owned(),
                    "-P".to_owned(),
                    "--count-matches".to_owned(),
                    "(alpha)\\n  (detail)+: (?=beta)".to_owned()
                ])
            ))?)
        ))? == "2\n")
    );
    assert!(
        ((whole_out(
            &(ml_doc),
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-U".to_owned(),
                    "-P".to_owned(),
                    "(alpha)\\n  (detail)+: (?=beta)".to_owned()
                ])
            ))?)
        ))? == "alpha\n  detail: beta\nalpha\n  detaildetail: beta\n")
    );
    assert!(
        ((whole_out(
            &(ml_doc),
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-U".to_owned(),
                    "-P".to_owned(),
                    "-m".to_owned(),
                    "1".to_owned(),
                    "(alpha)\\n  (detail)+: (?=beta)".to_owned()
                ])
            ))?)
        ))? == "alpha\n  detail: beta\n")
    );
    assert!(
        ((whole_out(
            &(ml_doc),
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-U".to_owned(),
                    "-P".to_owned(),
                    "-c".to_owned(),
                    "-m".to_owned(),
                    "1".to_owned(),
                    "(alpha)\\n  (detail)+: (?=beta)".to_owned()
                ])
            ))?)
        ))? == "1\n")
    );
    let mut same_ln: String = "alpha\n  detail: beta and alpha\n  detail: beta".to_owned();
    assert!(
        ((whole_out(
            &(same_ln),
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-U".to_owned(),
                    "-P".to_owned(),
                    "-c".to_owned(),
                    "(alpha)\\n  (detail)+: (?=beta)".to_owned()
                ])
            ))?)
        ))? == "2\n")
    );
    assert!(
        ((whole_out(
            &(same_ln),
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-U".to_owned(),
                    "-P".to_owned(),
                    "(alpha)\\n  (detail)+: (?=beta)".to_owned()
                ])
            ))?)
        ))? == "alpha\n  detail: beta and alpha\n  detail: beta\n")
    );
    assert!(
        ((whole_out(
            "alpha\n  detail: beta\n",
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-U".to_owned(),
                    "-P".to_owned(),
                    "-o".to_owned(),
                    "-r".to_owned(),
                    "$1/$2".to_owned(),
                    "(alpha)\\n  (detail)+: (?=beta)".to_owned()
                ])
            ))?)
        ))? == "alpha/detail\n")
    );
    assert!(
        ((whole_out(
            "dup\ndup\ndup\ndiff\n",
            &((argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-U".to_owned(),
                    "-P".to_owned(),
                    "-c".to_owned(),
                    "^([a-z]+)\\n\\1$".to_owned()
                ])
            ))?)
        ))? == "1\n")
    );
    let mut o_st: Options = (argv_opts(
        &([
            "-I".to_owned(),
            "-N".to_owned(),
            "--stats".to_owned(),
            "-U".to_owned(),
            "-P".to_owned(),
            "-c".to_owned(),
            "(alpha)\\n  (detail)+: (?=beta)".to_owned(),
        ]),
    ))?;
    let mut s_st: Bytes = Vec::<u8>::new();
    let mut c_st: Ctx = Ctx_new(0, 0);
    let mut sh_st: Shape = file_shape(&(o_st));
    let mut p_st: Paint = make_paint(("m.txt").as_bytes(), &(o_st), false, sh_st);
    let mut ml_bytes: Vec<u8> = (ml_doc).as_bytes().to_vec();
    let mut h_st: FileHit = (search_multiline_slice(
        ("m.txt").as_bytes(),
        &(o_st),
        &((Engine_new(&(o_st)))?),
        false,
        &((ml_bytes).as_slice()),
        BinaryCheck::Checked,
        &mut (s_st),
        &mut (c_st),
        &(p_st),
        sh_st,
    ))?;
    assert!(
        (((h_st.matched && (h_st.matches == 2)) && (h_st.matched_lines == 4))
            && ((utf8(&(s_st)))? == "2\n"))
    );
    {
        let _layers = layer("std.sys.SystemFs,std.os.Libc,EmptyEnv,std.tasks.Tasks.Deterministic");
        {
            let mut root: String =
                (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_up_mmap".to_owned()))?;
            defer!(t_cleanup(&(root)));
            let mut big_p: String = std_path_join(&(root), "huge_ml.txt");
            let mut big_b: Bytes = Vec::<u8>::with_capacity(2_200_000);
            for _i in 0..105_000 {
                (big_b).extend_from_slice(("alpha\n  detail: beta\n").as_bytes());
            }
            (std_sys_Fs_write(&((big_p).to_owned()), &(text(&((utf8(&(big_b)))?)))))?;
            let mut scratch: Bytes = Vec::<u8>::new();
            let mut sink: Bytes = Vec::<u8>::new();
            let mut ctx: Ctx = Ctx_new(0, 0);
            let mut o_hc: Options = (argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-U".to_owned(),
                    "-P".to_owned(),
                    "-c".to_owned(),
                    "(alpha)\\n  (detail)+: (?=beta)".to_owned(),
                ]),
            ))?;
            let mut h_hc: FileHit = (search_file(
                ((big_p).to_owned()).as_bytes(),
                &(o_hc),
                &((Engine_new(&(o_hc)))?),
                false,
                PathOrigin::Explicit,
                &mut (scratch),
                &mut (sink),
                &mut (ctx),
                SinkMode::Buffer,
            ))?;
            assert!(
                ((h_hc.matched && (h_hc.matches == 105_000)) && ((utf8(&(sink)))? == "105000\n"))
            );
            (sink).clear();
            let mut o_hl: Options = (argv_opts(
                &([
                    "-U".to_owned(),
                    "-P".to_owned(),
                    "-l".to_owned(),
                    "(alpha)\\n  (detail)+: (?=beta)".to_owned(),
                ]),
            ))?;
            let mut h_hl: FileHit = (search_file(
                ((big_p).to_owned()).as_bytes(),
                &(o_hl),
                &((Engine_new(&(o_hl)))?),
                false,
                PathOrigin::Explicit,
                &mut (scratch),
                &mut (sink),
                &mut (ctx),
                SinkMode::Buffer,
            ))?;
            assert!((h_hl.matched && ((utf8(&(sink)))? == format!("{}\n", big_p))));
            (sink).clear();
            let mut o_hm: Options = (argv_opts(
                &([
                    "-I".to_owned(),
                    "-N".to_owned(),
                    "-U".to_owned(),
                    "-P".to_owned(),
                    "-m".to_owned(),
                    "2".to_owned(),
                    "(alpha)\\n  (detail)+: (?=beta)".to_owned(),
                ]),
            ))?;
            let mut h_hm: FileHit = (search_file(
                (big_p).as_bytes(),
                &(o_hm),
                &((Engine_new(&(o_hm)))?),
                false,
                PathOrigin::Explicit,
                &mut (scratch),
                &mut (sink),
                &mut (ctx),
                SinkMode::Buffer,
            ))?;
            assert!(
                (h_hm.matched
                    && ((utf8(&(sink)))? == "alpha\n  detail: beta\nalpha\n  detail: beta\n"))
            );
        }
    };
    Ok(())
}

// apps/bgrep/parallel_tests.blood:1981
/// v0.1.1 all 9 fixes: par_threads(0), -P UCP word, (?-u) raw bytes, -w invalid UTF-8, >1024 bounds, --stats/--json -q, -L -t, (?|...) -r, and P0 match limit
#[test]
fn test_parallel_tests_1981() -> Result<(), TestError> {
    {
        let _layers = layer(
            "walk.DarwinBulkSys,std.sys.SystemFs,std.sys.SystemStdio,std.sys.SystemProcess,std.os.Libc,EmptyEnv,std.tasks.Tasks.Deterministic",
        );
        {
            let mut cpus: usize = std_os_cpu_count();
            let mut exp_auto: usize = if (cpus <= 1) {
                1
            } else if (cpus > PAR_AUTO_MAX_WORKERS) {
                PAR_AUTO_MAX_WORKERS
            } else {
                cpus
            };
            assert!((par_threads(0) == exp_auto));
            assert!(
                (((par_threads(1) == 1) && (par_threads(24) == 24)) && (par_threads(64) == 32))
            );
            assert!(
                ((whole_out(
                    "কোন\n",
                    &((argv_opts(
                        &([
                            "-I".to_owned(),
                            "-N".to_owned(),
                            "-P".to_owned(),
                            "-o".to_owned(),
                            "\\w+".to_owned()
                        ])
                    ))?)
                ))? == "ক\nন\n")
            );
            assert!(
                ((whole_out(
                    "কোন\n",
                    &((argv_opts(
                        &([
                            "-I".to_owned(),
                            "-N".to_owned(),
                            "-o".to_owned(),
                            "\\w+".to_owned()
                        ])
                    ))?)
                ))? == "কোন\n")
            );
            assert!(
                ((whole_out(
                    "কোন\n",
                    &((argv_opts(
                        &([
                            "-I".to_owned(),
                            "-N".to_owned(),
                            "-P".to_owned(),
                            "-o".to_owned(),
                            "-w".to_owned(),
                            "ক".to_owned()
                        ])
                    ))?)
                ))? == "ক\n")
            );
            assert!(
                ((whole_out(
                    "কোন\n",
                    &((argv_opts(
                        &([
                            "-I".to_owned(),
                            "-N".to_owned(),
                            "-o".to_owned(),
                            "-w".to_owned(),
                            "ক".to_owned()
                        ])
                    ))?)
                ))? == "")
            );
            let mut raw_line: Vec<u8> = ("a").as_bytes().to_vec();
            (raw_line).push(0xffu8);
            for b in (("b c\na b").as_bytes().to_vec()).iter().cloned() {
                (raw_line).push(b);
            }
            (raw_line).push(0xffu8);
            for b in (("c\n").as_bytes().to_vec()).iter().cloned() {
                (raw_line).push(b);
            }
            let mut o_raw: Options =
                (argv_opts(&(["-a".to_owned(), "-c".to_owned(), "(?-u:\\xff)".to_owned()])))?;
            assert!(
                ((count_block(
                    &((raw_line).as_slice()),
                    &(o_raw),
                    &((Engine_new(&(o_raw)))?),
                    None
                ))? == 2)
            );
            let mut o_wl: Options = (argv_opts(
                &([
                    "-a".to_owned(),
                    "-w".to_owned(),
                    "-o".to_owned(),
                    "b".to_owned(),
                ]),
            ))?;
            assert!(
                ((((scan_block(
                    &((raw_line).as_slice()),
                    &(o_wl),
                    &((Engine_new(&(o_wl)))?),
                    None,
                    true
                ))?)
                .lines)
                    .len()
                    == 0)
            );
            let mut o_wa: Options = (argv_opts(
                &([
                    "-a".to_owned(),
                    "-w".to_owned(),
                    "-o".to_owned(),
                    "b|z".to_owned(),
                ]),
            ))?;
            assert!(
                ((((scan_block(
                    &((raw_line).as_slice()),
                    &(o_wa),
                    &((Engine_new(&(o_wa)))?),
                    None,
                    true
                ))?)
                .lines)
                    .len()
                    == 0)
            );
            let mut o_wb_exp: Options =
                (argv_opts(&(["-a".to_owned(), "-o".to_owned(), "\\bb\\b".to_owned()])))?;
            assert!(
                ((((scan_block(
                    &((raw_line).as_slice()),
                    &(o_wb_exp),
                    &((Engine_new(&(o_wb_exp)))?),
                    None,
                    true
                ))?)
                .lines)
                    .len()
                    == 2)
            );
            let mut xs1500: String = "".to_owned();
            for _i in 0..1500 {
                (xs1500).push_str("x");
            }
            (xs1500).push_str("\n");
            assert!(
                ((whole_out(
                    &(xs1500),
                    &((argv_opts(
                        &([
                            "-I".to_owned(),
                            "-N".to_owned(),
                            "-c".to_owned(),
                            "x{1500}".to_owned()
                        ])
                    ))?)
                ))? == "1\n")
            );
            assert!(
                ((whole_out(
                    &(xs1500),
                    &((argv_opts(
                        &([
                            "-I".to_owned(),
                            "-N".to_owned(),
                            "-P".to_owned(),
                            "-c".to_owned(),
                            "x{1500}".to_owned()
                        ])
                    ))?)
                ))? == "1\n")
            );
            assert!(
                ((whole_out(
                    "xxxxxx\n",
                    &((argv_opts(
                        &([
                            "-I".to_owned(),
                            "-N".to_owned(),
                            "-c".to_owned(),
                            "x{2}{3}".to_owned()
                        ])
                    ))?)
                ))? == "1\n")
            );
            let mut o_q: Options = (argv_opts(&(["-q".to_owned(), "hit".to_owned()])))?;
            let mut o_sq: Options =
                (argv_opts(&(["--stats".to_owned(), "-q".to_owned(), "hit".to_owned()])))?;
            let mut o_jq: Options =
                (argv_opts(&(["--json".to_owned(), "-q".to_owned(), "hit".to_owned()])))?;
            assert!(
                ((Options_stop_on_match(&(o_q)) && !(Options_stop_on_match(&(o_sq))))
                    && !(Options_stop_on_match(&(o_jq))))
            );
            assert!(
                (((matches!(file_limit(&(o_q)), Some(1usize)))
                    && (matches!(file_limit(&(o_sq)), None)))
                    && (matches!(file_limit(&(o_jq)), None)))
            );
            let mut root: String =
                (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_v011".to_owned()))?;
            defer!({
                let _ = std_sys_Fs_remove_tree(&(root));
            });
            let mut sym_ok: bool =
                (t_try_make_file_link("nowhere", &(t_host_join(&(root), ".x"))))?;
            let mut broken_sym_checked: bool = if sym_ok {
                let _ = (t_try_make_file_link("nowhere", &(t_host_join(&(root), "y"))))?;
                let _ = (t_try_make_file_link("nowhere", &(t_host_join(&(root), "z.py"))))?;
                let mut o_lt: Options = (argv_opts(
                    &([
                        "-L".to_owned(),
                        "-t".to_owned(),
                        "py".to_owned(),
                        "--files".to_owned(),
                        (root).to_owned(),
                    ]),
                ))?;
                let mut totals_lt: Totals = Totals {
                    searches: 0,
                    matched_files: 0,
                    bytes: 0,
                    lines: 0,
                    matches: 0,
                    bytes_printed: 0,
                    elapsed_ns: 0,
                };
                let mut sink_lt: Bytes = Vec::<u8>::new();
                let mut ctx_lt: Ctx = Ctx_new(0, 0);
                let mut out_lt: ParDirOutcome = (par_search_dir(
                    ((root).to_owned()).as_bytes(),
                    RootPrefix::Keep,
                    &(None),
                    &([]),
                    &(o_lt),
                    &((Engine_new(&(o_lt)))?),
                    false,
                    1,
                    SinkMode::Buffer,
                    &mut (totals_lt),
                    &mut (sink_lt),
                    &mut (ctx_lt),
                ))?;
                let mut root_clean: String =
                    (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_v011_clean".to_owned()))?;
                defer!({
                    let _ = std_sys_Fs_remove_tree(&(root_clean));
                });
                let _ = (t_try_make_file_link("nowhere", &(t_host_join(&(root_clean), ".x"))))?;
                let _ = (t_try_make_file_link("nowhere", &(t_host_join(&(root_clean), "y"))))?;
                let mut o_lt2: Options = (argv_opts(
                    &([
                        "-L".to_owned(),
                        "-t".to_owned(),
                        "py".to_owned(),
                        "--files".to_owned(),
                        (root_clean).to_owned(),
                    ]),
                ))?;
                let mut totals_lt2: Totals = Totals {
                    searches: 0,
                    matched_files: 0,
                    bytes: 0,
                    lines: 0,
                    matches: 0,
                    bytes_printed: 0,
                    elapsed_ns: 0,
                };
                let mut sink_lt2: Bytes = Vec::<u8>::new();
                let mut ctx_lt2: Ctx = Ctx_new(0, 0);
                let mut out_lt2: ParDirOutcome = (par_search_dir(
                    (root_clean).as_bytes(),
                    RootPrefix::Keep,
                    &(None),
                    &([]),
                    &(o_lt2),
                    &((Engine_new(&(o_lt2)))?),
                    false,
                    1,
                    SinkMode::Buffer,
                    &mut (totals_lt2),
                    &mut (sink_lt2),
                    &mut (ctx_lt2),
                ))?;
                ((((out_lt.had_error && !(out_lt.matched)) && ((sink_lt).len() == 0))
                    && !(out_lt2.had_error))
                    && !(out_lt2.matched))
            } else {
                true
            };
            assert!(broken_sym_checked);
            assert!(
                ((whole_out(
                    "x y\n",
                    &((argv_opts(
                        &([
                            "-I".to_owned(),
                            "-N".to_owned(),
                            "-P".to_owned(),
                            "(?|(?<a>x)|(?<b>y))".to_owned(),
                            "-r".to_owned(),
                            "[$a|$b]".to_owned()
                        ])
                    ))?)
                ))? == "[x|x] [y|y]\n")
            );
            assert!(
                (fmt_errno_msg(("evil.txt").as_bytes(), ERR_PCRE_MATCH_LIMIT)
                    == "bgrep: evil.txt: PCRE2: error matching: match limit exceeded")
            );
            let mut evil_p: String = std_path_join(&(root), "evil.txt");
            let mut evil_b: Vec<u8> = vec![b'a'; 43];
            (evil_b)[40] = b'!';
            (evil_b)[41] = b'b';
            (evil_b)[42] = b'\n';
            (std_sys_Fs_write(&(evil_p), &(evil_b)))?;
            let mut o_ev: Options = (argv_opts(
                &([
                    "-P".to_owned(),
                    "((a+)+)b\\1".to_owned(),
                    (evil_p).to_owned(),
                ]),
            ))?;
            let mut sc_ev: Bytes = Vec::<u8>::new();
            let mut sk_ev: Bytes = Vec::<u8>::new();
            let mut cx_ev: Ctx = Ctx_new(0, 0);
            let mut got_code: i32 = 0;
            match (|| -> Result<_, Many> {
                Ok({
                    let _ = (search_file(
                        (evil_p).as_bytes(),
                        &(o_ev),
                        &((Engine_new(&(o_ev)))?),
                        false,
                        PathOrigin::Explicit,
                        &mut (sc_ev),
                        &mut (sk_ev),
                        &mut (cx_ev),
                        SinkMode::Buffer,
                    ))?;
                })
            })() {
                Ok(value) => value,
                Err(Many::Errno(Errno { code: code })) => {
                    got_code = code;
                }
                Err(e) => return Err(e.into()),
            };
            assert!((got_code == ERR_PCRE_MATCH_LIMIT));
        }
    };
    Ok(())
}

// apps/bgrep/parallel_tests.blood:2078
/// unsorted flush separator honors --context-separator, empty, disabled, and --crlf
#[test]
fn test_parallel_tests_2078() -> Result<(), TestError> {
    let mut o: Options = Options_new();
    o.before = 1;
    assert!(matches!(file_shape(&(o)), Shape::Context));
    let mut b: Bytes = Vec::<u8>::new();
    assert!((push_group_sep_if_needed(&mut (b), &(o)) == 3));
    assert!((String::from_utf8_lossy(&((b).as_slice())).into_owned() == "--\n"));
    (b).clear();
    o.context_separator = Some("~~".to_owned());
    assert!((push_group_sep_if_needed(&mut (b), &(o)) == 3));
    assert!((String::from_utf8_lossy(&((b).as_slice())).into_owned() == "~~\n"));
    (b).clear();
    o.context_separator = Some("".to_owned());
    assert!((push_group_sep_if_needed(&mut (b), &(o)) == 1));
    assert!((String::from_utf8_lossy(&((b).as_slice())).into_owned() == "\n"));
    (b).clear();
    o.context_separator = None;
    assert!(((push_group_sep_if_needed(&mut (b), &(o)) == 0) && ((b).len() == 0)));
    o.context_separator = Some("~~".to_owned());
    o.crlf = true;
    (b).clear();
    assert!((push_group_sep_if_needed(&mut (b), &(o)) == 4));
    assert!((String::from_utf8_lossy(&((b).as_slice())).into_owned() == "~~\r\n"));
    (b).clear();
    o.crlf = false;
    o.context_separator = None;
    o.heading = true;
    assert!((push_group_sep_if_needed(&mut (b), &(o)) == 1));
    assert!((String::from_utf8_lossy(&((b).as_slice())).into_owned() == "\n"));
    Ok(())
}

// apps/bgrep/parallel_tests.blood:2110
pub fn explicit_huge_run(
    mut path: &str,
    mut argv: &Vec<String>,
    mut threads: usize,
) -> Result<(FileHit, String), Many> {
    Ok({
        let mut opts: Options = (parse_argv(&((*argv).as_slice())))?;
        opts.threads = threads;
        let mut e: Engine = (Engine_new(&(opts)))?;
        let mut color: bool = matches!(opts.color, std_sys_ColorMode::Always);
        let mut scratch: Bytes = Vec::<u8>::new();
        let mut sink: Bytes = Vec::<u8>::with_capacity(4096);
        let mut ctx: Ctx = Ctx_new(opts.before, opts.after);
        let mut hit: FileHit = (search_file(
            (path).as_bytes(),
            &(opts),
            &(e),
            color,
            PathOrigin::Explicit,
            &mut (scratch),
            &mut (sink),
            &mut (ctx),
            SinkMode::Buffer,
        ))?;
        (hit, (utf8(&(sink)))?)
    })
}

// apps/bgrep/parallel_tests.blood:2122
/// huge serial and parallel searches agree across NUL skips, a lone match past a late NUL, and no match
#[test]
fn test_parallel_tests_2122() -> Result<(), TestError> {
    if (std_os_windows() || (std_os_target_os() == 3u8)) {
        return Ok(());
    };
    {
        let _layers = layer("std.sys.SystemFs,std.os.Libc,std.tasks.Tasks.Deterministic");
        {
            let mut root: String =
                (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_huge_nul".to_owned()))?;
            defer!(t_cleanup(&(root)));
            let mut path: String = std_path_join(&(root), "big.txt");
            let mut nul_path: String = std_path_join(&(root), "big_nul.bin");
            let mut late_path: String = std_path_join(&(root), "late_nul.bin");
            let mut pad: String =
                "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef\n".to_owned();
            let mut big: Bytes = Vec::<u8>::with_capacity((PAR_HUGE_MIN + 131072));
            let mut i: usize = 0;
            while ((big).len() < (PAR_HUGE_MIN + 65536)) {
                if ((i % 8192) == 0) {
                    (big).extend_from_slice(("hit fn alpha\n").as_bytes());
                } else {
                    (big).extend_from_slice((pad).as_bytes());
                };
                i = (i + 1);
            }
            let mut bn: Bytes = Vec::<u8>::with_capacity((big).len());
            (bn).extend_from_slice(&((big).as_slice()));
            let mut _ns: &mut [u8] = {
                let end = 100001;
                &mut (bn)[100000..end]
            };
            (_ns)[0] = 0u8;
            let mut late: Bytes = Vec::<u8>::with_capacity((PAR_HUGE_MIN + 131072));
            while ((late).len() < PAR_HUGE_MIN) {
                (late).extend_from_slice((pad).as_bytes());
            }
            (late).extend_from_slice(("hit fn alpha\n").as_bytes());
            while ((late).len() < (PAR_HUGE_MIN + 65536)) {
                (late).extend_from_slice((pad).as_bytes());
            }
            let mut _ln: &mut [u8] = {
                let end = 100001;
                &mut (late)[100000..end]
            };
            (_ln)[0] = 0u8;
            let mut w1: std_os_Fd = (std_sys_Fs_open(&(path), std_sys_OpenHow::Truncate))?;
            defer!(std_sys_close_quiet(w1.clone()));
            (std_sys_Fs_write_all(w1.clone(), (big).as_slice()))?;
            let mut w2: std_os_Fd = (std_sys_Fs_open(&(nul_path), std_sys_OpenHow::Truncate))?;
            defer!(std_sys_close_quiet(w2.clone()));
            (std_sys_Fs_write_all(w2.clone(), (bn).as_slice()))?;
            let mut w3: std_os_Fd = (std_sys_Fs_open(&(late_path), std_sys_OpenHow::Truncate))?;
            defer!(std_sys_close_quiet(w3.clone()));
            (std_sys_Fs_write_all(w3.clone(), (late).as_slice()))?;
            let mut files: Vec<String> =
                vec![path.to_owned(), nul_path.to_owned(), (late_path).to_owned()];
            let mut cases: Vec<Vec<String>> = vec![
                vec!["-c".to_owned(), "fn ".to_owned()],
                vec!["-l".to_owned(), "fn ".to_owned()],
                vec!["-q".to_owned(), "fn ".to_owned()],
                vec!["--files-without-match".to_owned(), "fn ".to_owned()],
                vec!["fn ".to_owned()],
                vec!["-c".to_owned(), "[f]n ".to_owned()],
                vec!["-l".to_owned(), "[f]n ".to_owned()],
                vec!["-q".to_owned(), "[f]n ".to_owned()],
                vec!["--files-without-match".to_owned(), "[f]n ".to_owned()],
                vec!["[f]n ".to_owned()],
                vec!["-c".to_owned(), "zzz".to_owned()],
                vec!["-l".to_owned(), "zzz".to_owned()],
                vec!["-q".to_owned(), "zzz".to_owned()],
                vec!["--files-without-match".to_owned(), "zzz".to_owned()],
                vec!["zzz".to_owned()],
            ];
            for fi in 0..(files).len() {
                for ci in 0..(cases).len() {
                    let (h1, o1): (FileHit, String) =
                        (explicit_huge_run(&((files)[fi]), &(((cases)[ci]).clone()), 1))?;
                    let (h4, o4): (FileHit, String) =
                        (explicit_huge_run(&((files)[fi]), &(((cases)[ci]).clone()), 4))?;
                    assert!(((h1.matched == h4.matched) && (h1.matched_lines == h4.matched_lines)));
                    assert!((o1 == o4));
                }
            }
            let mut late_line: String = format!("{}\n", late_path);
            let (hc, _oc): (FileHit, String) =
                (explicit_huge_run(&(late_path), &(vec!["-c".to_owned(), "fn ".to_owned()]), 4))?;
            assert!((hc.matched && (hc.matched_lines == 1)));
            let (hq, oq): (FileHit, String) =
                (explicit_huge_run(&(late_path), &(vec!["-q".to_owned(), "fn ".to_owned()]), 4))?;
            assert!((hq.matched && (oq == "")));
            let (_hl, ol): (FileHit, String) =
                (explicit_huge_run(&(late_path), &(vec!["-l".to_owned(), "fn ".to_owned()]), 4))?;
            assert!((ol == late_line));
            let (_hw, ow): (FileHit, String) = (explicit_huge_run(
                &(late_path),
                &(vec!["--files-without-match".to_owned(), "fn ".to_owned()]),
                4,
            ))?;
            assert!((ow == ""));
            let (hz, _oz): (FileHit, String) =
                (explicit_huge_run(&(late_path), &(vec!["-c".to_owned(), "zzz".to_owned()]), 4))?;
            assert!(!(hz.matched));
            let (_hzl, ozl): (FileHit, String) =
                (explicit_huge_run(&(late_path), &(vec!["-l".to_owned(), "zzz".to_owned()]), 4))?;
            assert!((ozl == ""));
            let (_hzw, ozw): (FileHit, String) = (explicit_huge_run(
                &(late_path),
                &(vec!["--files-without-match".to_owned(), "zzz".to_owned()]),
                4,
            ))?;
            assert!((ozw == late_line));
        }
    };
    Ok(())
}

// apps/bgrep/parallel_tests.blood:2196
/// flat_dir_wants_par gates small flat directories by size and preserves sorted/unsorted parity
#[test]
fn test_parallel_tests_2196() -> Result<(), TestError> {
    {
        let _layers = layer(
            "walk.DarwinBulkSys,std.sys.SystemProcess,std.sys.SystemFs,std.os.Libc,FakePipe,std.tasks.Tasks.Deterministic",
        );
        {
            let mut root: String =
                (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_flatpar".to_owned()))?;
            defer!(t_cleanup(&(root)));
            let mut d_tiny: String = std_path_join(&(root), "tiny");
            let mut d_one: String = std_path_join(&(root), "one_big");
            let mut d_big: String = std_path_join(&(root), "multi_big");
            (std_sys_Fs_make_dir_all(&(d_tiny)))?;
            (std_sys_Fs_make_dir_all(&(d_one)))?;
            (std_sys_Fs_make_dir_all(&(d_big)))?;
            for i in 0..10 {
                (std_sys_Fs_write(
                    &(std_path_join(&(d_tiny), &(format!("f{}.txt", i)))),
                    &(("alpha beta\n").as_bytes().to_vec()),
                ))?;
                (std_sys_Fs_write(
                    &(std_path_join(&(d_one), &(format!("f{}.txt", i)))),
                    &(("alpha beta\n").as_bytes().to_vec()),
                ))?;
            }
            let mut line64: String =
                "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcde\n".to_owned();
            let mut big_1200k: Bytes = Vec::<u8>::with_capacity(1_228_864usize);
            for _ in 0usize..19_200usize {
                (big_1200k).extend_from_slice((line64).as_bytes());
            }
            (big_1200k).extend_from_slice(("NEEDLE_ONE\n").as_bytes());
            let mut big_vec: Vec<u8> = ((utf8(&(big_1200k)))?).as_bytes().to_vec();
            let mut mid_300k: Bytes = Vec::<u8>::with_capacity(307_264usize);
            for _ in 0usize..4_800usize {
                (mid_300k).extend_from_slice((line64).as_bytes());
            }
            (mid_300k).extend_from_slice(("NEEDLE_TWO\nNEEDLE_TWO\n").as_bytes());
            let mut mid_vec: Vec<u8> = ((utf8(&(mid_300k)))?).as_bytes().to_vec();
            (std_sys_Fs_write(&(std_path_join(&(d_one), "huge.txt")), &(big_vec)))?;
            (std_sys_Fs_write(
                &(std_path_join(&(d_big), "a_small.txt")),
                &(("NEEDLE_THREE\n").as_bytes().to_vec()),
            ))?;
            (std_sys_Fs_write(&(std_path_join(&(d_big), "b_mid.txt")), &(mid_vec)))?;
            (std_sys_Fs_write(&(std_path_join(&(d_big), "c_big.txt")), &(big_vec)))?;
            let mut opts_def: Options = (argv_opts(&(["-c".to_owned(), "NEEDLE".to_owned()])))?;
            let mut opts_files: Options = (argv_opts(&(["--files".to_owned()])))?;
            let mut opts_max: Options = (argv_opts(
                &([
                    "-c".to_owned(),
                    "--max-filesize".to_owned(),
                    "500K".to_owned(),
                    "NEEDLE".to_owned(),
                ]),
            ))?;
            let mut dent: Bytes = Vec::<u8>::new();
            let mut names: Bytes = Vec::<u8>::new();
            let mut spans: Vec<walk_RawDirItem> = vec![];
            let mut lcfg: ListCfg = ListCfg {
                has_excludes: false,
                sort_entries: false,
            };
            let mut fd_tiny: std_os_DirFd =
                (open_dir_cstr(&(make_cstr_bytes((d_tiny).as_bytes())), true))?;
            defer!(std_os_DirFd_close_quiet(fd_tiny.clone()));
            let _ = (bgrep_list_dir_raw(
                &(fd_tiny),
                &(opts_def),
                lcfg,
                &mut (dent),
                &mut (names),
                &mut (spans),
            ))?;
            assert!(
                !(flat_dir_wants_par(&(fd_tiny), &(names), &((spans).as_slice()), &(opts_def)))
            );
            let mut fd_one: std_os_DirFd =
                (open_dir_cstr(&(make_cstr_bytes((d_one).as_bytes())), true))?;
            defer!(std_os_DirFd_close_quiet(fd_one.clone()));
            let _ = (bgrep_list_dir_raw(
                &(fd_one),
                &(opts_def),
                lcfg,
                &mut (dent),
                &mut (names),
                &mut (spans),
            ))?;
            assert!(!(flat_dir_wants_par(&(fd_one), &(names), &((spans).as_slice()), &(opts_def))));
            let mut fd_big: std_os_DirFd =
                (open_dir_cstr(&(make_cstr_bytes((d_big).as_bytes())), true))?;
            defer!(std_os_DirFd_close_quiet(fd_big.clone()));
            let _ = (bgrep_list_dir_raw(
                &(fd_big),
                &(opts_def),
                lcfg,
                &mut (dent),
                &mut (names),
                &mut (spans),
            ))?;
            assert!(flat_dir_wants_par(
                &(fd_big),
                &(names),
                &((spans).as_slice()),
                &(opts_def)
            ));
            assert!(
                !(flat_dir_wants_par(&(fd_big), &(names), &((spans).as_slice()), &(opts_files)))
            );
            assert!(!(flat_dir_wants_par(&(fd_big), &(names), &((spans).as_slice()), &(opts_max))));
            let mut imax: usize = 0x7fff_ffff_ffff_ffffusize;
            let mut huge3: [walk_RawDirItem; 3] = [
                walk_RawDirItem {
                    off: 0u32,
                    len: 0u32,
                    kind: std_sys_FileKind::File,
                    meta: walk_BulkMeta {
                        present: true,
                        size: 2usize,
                        mode: 0x81A4u16,
                        disk: 0usize,
                        mtime_ns: 0i64,
                    },
                    hidden: false,
                    ino: 0usize,
                },
                walk_RawDirItem {
                    off: 0u32,
                    len: 0u32,
                    kind: std_sys_FileKind::File,
                    meta: walk_BulkMeta {
                        present: true,
                        size: imax,
                        mode: 0x81A4u16,
                        disk: 0usize,
                        mtime_ns: 0i64,
                    },
                    hidden: false,
                    ino: 0usize,
                },
                walk_RawDirItem {
                    off: 0u32,
                    len: 0u32,
                    kind: std_sys_FileKind::File,
                    meta: walk_BulkMeta {
                        present: true,
                        size: imax,
                        mode: 0x81A4u16,
                        disk: 0usize,
                        mtime_ns: 0i64,
                    },
                    hidden: false,
                    ino: 0usize,
                },
            ];
            assert!(flat_dir_wants_par(
                &(fd_tiny),
                &(names),
                &(huge3),
                &(opts_def)
            ));
            let mut opts_max_1g: Options = (argv_opts(
                &([
                    "-c".to_owned(),
                    "--max-filesize".to_owned(),
                    "1G".to_owned(),
                    "NEEDLE".to_owned(),
                ]),
            ))?;
            assert!(!(flat_dir_wants_par(&(fd_tiny), &(names), &(huge3), &(opts_max_1g))));
            let mut ordered: Vec<walk_RawDirItem> =
                sort_spans_desc_by_size(&(fd_big), &(names), &((spans).as_slice()), &(opts_def));
            assert!(((ordered).len() == 3usize));
            let mut n0: &[u8] = (&((names).as_slice())[(((ordered)[0]).off as usize)
                ..((((ordered)[0]).off + ((ordered)[0]).len) as usize)]);
            let mut n1: &[u8] = (&((names).as_slice())[(((ordered)[1]).off as usize)
                ..((((ordered)[1]).off + ((ordered)[1]).len) as usize)]);
            let mut n2: &[u8] = (&((names).as_slice())[(((ordered)[2]).off as usize)
                ..((((ordered)[2]).off + ((ordered)[2]).len) as usize)]);
            assert!(
                ((std_bytes_eq(n0, b"c_big.txt") && std_bytes_eq(n1, b"b_mid.txt"))
                    && std_bytes_eq(n2, b"a_small.txt"))
            );
            assert!((par_parity_ok(&(d_big), &(vec!["-c".to_owned(), "NEEDLE".to_owned()])))?);
            assert!(
                (par_parity_ok(
                    &(d_big),
                    &(vec![
                        "--no-ignore".to_owned(),
                        "-c".to_owned(),
                        "NEEDLE".to_owned()
                    ])
                ))?
            );
            assert!(
                (par_parity_ok(
                    &(d_big),
                    &(vec![
                        "--sort".to_owned(),
                        "path".to_owned(),
                        "-c".to_owned(),
                        "NEEDLE".to_owned()
                    ])
                ))?
            );
            assert!(
                (par_parity_ok(
                    &(d_big),
                    &(vec![
                        "--no-ignore".to_owned(),
                        "--sort".to_owned(),
                        "path".to_owned(),
                        "-c".to_owned(),
                        "NEEDLE".to_owned()
                    ])
                ))?
            );
            assert!((par_parity_ok(&(d_big), &(vec!["NEEDLE".to_owned()])))?);
            assert!(
                (par_parity_ok(
                    &(d_big),
                    &(vec!["--no-ignore".to_owned(), "NEEDLE".to_owned()])
                ))?
            );
            assert!((par_parity_ok(&(d_tiny), &(vec!["-c".to_owned(), "alpha".to_owned()])))?);
        }
    };
    Ok(())
}

// apps/bgrep/parallel_tests.blood:2279
/// flat_stripe_mode, find_next_nl_fd, run_flat_stripe_one, and huge mmap guards
#[test]
fn test_parallel_tests_2279() -> Result<(), TestError> {
    if (std_os_windows() || (std_os_target_os() == 3u8)) {
        return Ok(());
    };
    {
        let _layers = layer(
            "walk.DarwinBulkSys,std.sys.SystemFs,std.os.Libc,FakePipe,std.tasks.Tasks.Deterministic",
        );
        {
            let mut o_c: Options = (argv_opts(&(["-c".to_owned(), "needle".to_owned()])))?;
            let mut o_h: Options = (argv_opts(&(["-N".to_owned(), "needle".to_owned()])))?;
            let mut o_hn: Options = (argv_opts(&(["-n".to_owned(), "needle".to_owned()])))?;
            let mut o_v: Options =
                (argv_opts(&(["-c".to_owned(), "-v".to_owned(), "needle".to_owned()])))?;
            let mut o_o: Options = (argv_opts(&(["-o".to_owned(), "needle".to_owned()])))?;
            let mut o_m: Options = (argv_opts(
                &([
                    "-c".to_owned(),
                    "-m".to_owned(),
                    "1".to_owned(),
                    "needle".to_owned(),
                ]),
            ))?;
            let mut o_sp: Options = (argv_opts(
                &([
                    "-c".to_owned(),
                    "--sort".to_owned(),
                    "path".to_owned(),
                    "needle".to_owned(),
                ]),
            ))?;
            let mut o_sr: Options = (argv_opts(
                &([
                    "-c".to_owned(),
                    "--sortr".to_owned(),
                    "path".to_owned(),
                    "needle".to_owned(),
                ]),
            ))?;
            let mut o_cq: Options =
                (argv_opts(&(["-c".to_owned(), "-q".to_owned(), "needle".to_owned()])))?;
            assert!(matches!(
                flat_stripe_mode(&(o_c), false, file_shape(&(o_c)), 0usize, 4usize),
                None
            ));
            assert!(matches!(
                flat_stripe_mode(&(o_c), false, file_shape(&(o_c)), 1usize, 4usize),
                None
            ));
            assert!(matches!(
                flat_stripe_mode(&(o_c), false, file_shape(&(o_c)), 4usize, 0usize),
                None
            ));
            assert!(matches!(
                flat_stripe_mode(&(o_c), false, file_shape(&(o_c)), 4usize, 1usize),
                None
            ));
            assert!(matches!(
                flat_stripe_mode(&(o_c), false, file_shape(&(o_c)), 4usize, 65usize),
                None
            ));
            assert!(matches!(
                flat_stripe_mode(&(o_c), false, file_shape(&(o_c)), 4usize, 2usize),
                Some(FlatStripeMode::Count)
            ));
            assert!(matches!(
                flat_stripe_mode(&(o_h), false, file_shape(&(o_h)), 2usize, 2usize),
                Some(FlatStripeMode::Human)
            ));
            assert!(matches!(
                flat_stripe_mode(&(o_sp), false, file_shape(&(o_sp)), 2usize, 2usize),
                Some(FlatStripeMode::Count)
            ));
            assert!(matches!(
                flat_stripe_mode(&(o_sr), false, file_shape(&(o_sr)), 2usize, 2usize),
                None
            ));
            assert!(matches!(
                flat_stripe_mode(&(o_hn), false, file_shape(&(o_hn)), 2usize, 2usize),
                None
            ));
            assert!(matches!(
                flat_stripe_mode(&(o_v), false, file_shape(&(o_v)), 2usize, 2usize),
                None
            ));
            assert!(matches!(
                flat_stripe_mode(&(o_o), false, file_shape(&(o_o)), 2usize, 2usize),
                None
            ));
            assert!(matches!(
                flat_stripe_mode(&(o_m), false, file_shape(&(o_m)), 2usize, 2usize),
                None
            ));
            assert!(matches!(
                flat_stripe_mode(&(o_cq), false, file_shape(&(o_cq)), 4usize, 2usize),
                None
            ));
            assert!(matches!(
                flat_stripe_mode(&(o_c), false, Shape::Quiet, 4usize, 2usize),
                None
            ));
            let mut peek: Bytes = Vec::<u8>::new();
            let mut umax: usize = usize::MAX;
            assert!(matches!(
                find_next_nl_fd(-(1i32), 0usize, 0usize, 4096usize, &mut (peek)),
                None
            ));
            assert!(matches!(
                find_next_nl_fd(-(1i32), 10usize, 10usize, 4096usize, &mut (peek)),
                None
            ));
            assert!(matches!(
                find_next_nl_fd(-(1i32), 0usize, 100usize, 0usize, &mut (peek)),
                None
            ));
            assert!(matches!(
                find_next_nl_fd(-(1i32), umax, umax, umax, &mut (peek)),
                None
            ));
            assert!(matches!(
                find_next_nl_fd(-(1i32), 0usize, 100usize, 4096usize, &mut (peek)),
                None
            ));
            let mut root: String =
                (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_w3guard".to_owned()))?;
            defer!(t_cleanup(&(root)));
            let mut fpath: String = std_path_join(&(root), "lines.txt");
            let mut content: Bytes = Vec::<u8>::with_capacity(9000usize);
            for _ in 0usize..8200usize {
                (content).push(b'x');
            }
            (content).push(NL);
            (content).extend_from_slice(b"tail");
            let mut wf1: std_os_Fd = (std_sys_Fs_open(&(fpath), std_sys_OpenHow::Truncate))?;
            defer!(std_os_close_quiet(wf1.clone()));
            (std_sys_Fs_write_all(wf1.clone(), (content).as_slice()))?;
            let mut dir: std_os_DirFd =
                (open_dir_cstr(&(make_cstr_bytes((root).as_bytes())), true))?;
            defer!(std_os_DirFd_close_quiet(dir.clone()));
            let mut names: Bytes = Vec::<u8>::new();
            (names).extend_from_slice(b"lines.txt");
            (names).push(0u8);
            let mut fd: std_os_Fd = ((dir).open_file_at_in(names.clone(), 0usize, 9usize))?;
            defer!(std_os_close_quiet(fd.clone()));
            let mut raw_fd: i32 = ((fd).borrow()).raw_fd();
            assert!(
                (find_next_nl_fd(raw_fd, 0usize, (content).len(), 65536usize, &mut (peek))
                    == Some(8201usize))
            );
            assert!(matches!(
                find_next_nl_fd(raw_fd, 0usize, (content).len(), 4096usize, &mut (peek)),
                None
            ));
            assert!(matches!(
                find_next_nl_fd(raw_fd, 8201usize, (content).len(), 65536usize, &mut (peek)),
                None
            ));
            let mut sp_oob: walk_RawDirItem = walk_RawDirItem {
                off: 20u32,
                len: 5u32,
                kind: std_sys_FileKind::File,
                meta: walk_BulkMeta {
                    present: false,
                    size: 0usize,
                    mode: 0u16,
                    disk: 0usize,
                    mtime_ns: 0i64,
                },
                hidden: false,
                ino: 0usize,
            };
            let mut sp_ok: walk_RawDirItem = walk_RawDirItem {
                off: 0u32,
                len: 9u32,
                kind: std_sys_FileKind::File,
                meta: walk_BulkMeta {
                    present: false,
                    size: (content).len(),
                    mode: 0u16,
                    disk: 0usize,
                    mtime_ns: 0i64,
                },
                hidden: false,
                ino: 0usize,
            };
            let mut rbuf: Bytes = Vec::<u8>::new();
            let mut pbuf: Bytes = Vec::<u8>::new();
            let mut e_c: Engine = (Engine_new(&(o_c)))?;
            let mut used_a: std_sync_Atomic<usize> = std_sync_Atomic_new(0usize);
            let mut peak_a: std_sync_Atomic<usize> = std_sync_Atomic_new(0usize);
            assert!(
                ((run_flat_stripe_one(
                    &(dir),
                    &(names),
                    sp_oob,
                    FlatStripe {
                        file_idx: 0usize,
                        start: 0usize,
                        end: 1usize
                    },
                    &(used_a),
                    &(peak_a),
                    4096usize,
                    b"",
                    FlatStripeMode::Count,
                    &(o_c),
                    &(e_c),
                    &mut (rbuf),
                    &mut (pbuf)
                ))
                .err == COUNT_RANGE_FALLBACK)
            );
            assert!(
                ((run_flat_stripe_one(
                    &(dir),
                    &(names),
                    sp_ok,
                    FlatStripe {
                        file_idx: 0usize,
                        start: 5usize,
                        end: 3usize
                    },
                    &(used_a),
                    &(peak_a),
                    4096usize,
                    b"",
                    FlatStripeMode::Count,
                    &(o_c),
                    &(e_c),
                    &mut (rbuf),
                    &mut (pbuf)
                ))
                .err == COUNT_RANGE_FALLBACK)
            );
            let mut r_empty: FlatStripeOut = run_flat_stripe_one(
                &(dir),
                &(names),
                sp_ok,
                FlatStripe {
                    file_idx: 0usize,
                    start: 4usize,
                    end: 4usize,
                },
                &(used_a),
                &(peak_a),
                4096usize,
                b"",
                FlatStripeMode::Count,
                &(o_c),
                &(e_c),
                &mut (rbuf),
                &mut (pbuf),
            );
            assert!(
                (((r_empty.err == 0i32) && (r_empty.count == 0usize))
                    && ((r_empty.out).len() == 0usize))
            );
            let mut e_h: Engine = (Engine_new(&(o_h)))?;
            let mut r_zcap: FlatStripeOut = run_flat_stripe_one(
                &(dir),
                &(names),
                sp_ok,
                FlatStripe {
                    file_idx: 0usize,
                    start: 0usize,
                    end: (content).len(),
                },
                &(used_a),
                &(peak_a),
                0usize,
                b"",
                FlatStripeMode::Human,
                &(o_h),
                &(e_h),
                &mut (rbuf),
                &mut (pbuf),
            );
            assert!(((r_zcap.err == COUNT_RANGE_FALLBACK) && ((r_zcap.out).len() == 0usize)));
            let mut next_a: std_sync_Atomic<usize> = std_sync_Atomic_new(0usize);
            let mut all_d: Vec<Vec<FlatStripeDone>> = Vec::<Vec<FlatStripeDone>>::new();
            fork_flat_stripes(
                0usize,
                &(dir),
                &(names),
                &([]),
                &([]),
                &([]),
                &(next_a),
                &(used_a),
                &(peak_a),
                0usize,
                b"",
                FlatStripeMode::Human,
                &(o_h),
                &(e_h),
                &mut (all_d),
            );
            assert!((((all_d).len() == 1usize) && (((all_d)[0]).len() == 0usize)));
            let mut all_max: Vec<Vec<FlatStripeDone>> = Vec::<Vec<FlatStripeDone>>::new();
            fork_flat_stripes(
                umax,
                &(dir),
                &(names),
                &([]),
                &([]),
                &([]),
                &(next_a),
                &(used_a),
                &(peak_a),
                umax,
                b"",
                FlatStripeMode::Count,
                &(o_c),
                &(e_c),
                &mut (all_max),
            );
            assert!(((all_max).len() == PAR_MAX_WORKERS));
            for wi in 0usize..(all_max).len() {
                assert!((((all_max)[wi]).len() == 0usize));
            }
            assert!(!(flat_stripe_reserve(&(used_a), &(peak_a), 0usize, 1usize)));
            assert!(
                (!(flat_stripe_reserve(&(used_a), &(peak_a), umax, umax))
                    || (((flat_stripe_fail(&(used_a), umax, 0i32)).out).len() == 0usize))
            );
            let mut sr_res: usize = 0usize;
            let mut sr_out: Bytes = Vec::<u8>::new();
            assert!(matches!(
                scan_flat_stripe_human(
                    b"",
                    &(o_h),
                    &(e_h),
                    0usize,
                    0usize,
                    umax,
                    &(used_a),
                    &(peak_a),
                    &mut (pbuf),
                    &mut (sr_out),
                    &mut (sr_res)
                ),
                Ok(0usize)
            ));
            assert!(matches!(
                scan_flat_stripe_human(
                    b"x\n",
                    &(o_h),
                    &(e_h),
                    0usize,
                    8192usize,
                    0usize,
                    &(used_a),
                    &(peak_a),
                    &mut (pbuf),
                    &mut (sr_out),
                    &mut (sr_res)
                ),
                Err(COUNT_RANGE_FALLBACK)
            ));
            assert!(matches!(
                scan_flat_stripe_human(
                    b"x\n",
                    &(o_h),
                    &(e_h),
                    8192usize,
                    8192usize,
                    umax,
                    &(used_a),
                    &(peak_a),
                    &mut (pbuf),
                    &mut (sr_out),
                    &mut (sr_res)
                ),
                Err(COUNT_RANGE_FALLBACK)
            ));
            let _ = std_sync_Atomic_into_inner(next_a.clone());
            assert!((std_sync_Atomic_into_inner(used_a.clone()) == 0usize));
            let _ = std_sync_Atomic_into_inner(peak_a.clone());
            let mut t_tot: Totals = Totals {
                searches: 0,
                matched_files: 0,
                bytes: 0,
                lines: 0,
                matches: 0,
                bytes_printed: 0,
                elapsed_ns: 0,
            };
            let mut t_sink: Bytes = Vec::<u8>::new();
            let mut t_ctx: Ctx = Ctx_new(0usize, 0usize);
            let mut dflt_caps: ReorderCaps = default_reorder_caps();
            assert!(matches!(
                (try_search_flat_striped(
                    &(dir),
                    &(names),
                    &([]),
                    b"",
                    &([]),
                    &(walk_RootIgnore_empty()),
                    &(walk_DirIgnore_root(false)),
                    &(o_c),
                    &(e_c),
                    FlatStripeCfg {
                        workers: umax,
                        color: false,
                        sink_mode: SinkMode::Buffer,
                        caps: dflt_caps
                    },
                    &([]),
                    &mut (t_tot),
                    &mut (t_sink),
                    &mut (t_ctx)
                ))?,
                None
            ));
            let mut sdir: String = std_path_join(&(root), "stripe_big");
            (std_sys_Fs_make_dir_all(&(sdir)))?;
            let mut filler: String =
                "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcde\n".to_owned();
            let mut pad_blk: Bytes = Vec::<u8>::with_capacity(CHUNK);
            while ((pad_blk).len() < CHUNK) {
                (pad_blk).extend_from_slice((filler).as_bytes());
            }
            let mut fa_path: String = std_path_join(&(sdir), "a.txt");
            let mut fa: std_os_Fd = (std_sys_Fs_open(&(fa_path), std_sys_OpenHow::Truncate))?;
            defer!(std_os_close_quiet(fa.clone()));
            (std_sys_Fs_write_all(fa.clone(), b"first needle line\n"))?;
            for _ in 0usize..33usize {
                (std_sys_Fs_write_all(fa.clone(), (pad_blk).as_slice()))?;
            }
            (std_sys_Fs_write_all(fa.clone(), b"second needle line\n"))?;
            for _ in 0usize..33usize {
                (std_sys_Fs_write_all(fa.clone(), (pad_blk).as_slice()))?;
            }
            let mut fb_path: String = std_path_join(&(sdir), "b.txt");
            let mut fb: std_os_Fd = (std_sys_Fs_open(&(fb_path), std_sys_OpenHow::Truncate))?;
            defer!(std_os_close_quiet(fb.clone()));
            (std_sys_Fs_write_all(fb.clone(), b"third needle line\n"))?;
            for _ in 0usize..64usize {
                (std_sys_Fs_write_all(fb.clone(), (pad_blk).as_slice()))?;
            }
            let mut sfd: std_os_DirFd =
                (open_dir_cstr(&(make_cstr_bytes((sdir).as_bytes())), true))?;
            defer!(std_os_DirFd_close_quiet(sfd.clone()));
            let mut sdent: Bytes = Vec::<u8>::new();
            let mut snames: Bytes = Vec::<u8>::new();
            let mut sspans: Vec<walk_RawDirItem> = vec![];
            let mut o_cs: Options = (argv_opts(
                &([
                    "-H".to_owned(),
                    "-c".to_owned(),
                    "--sort".to_owned(),
                    "path".to_owned(),
                    "needle".to_owned(),
                ]),
            ))?;
            let _ = (bgrep_list_dir_raw(
                &(sfd),
                &(o_cs),
                ListCfg {
                    has_excludes: false,
                    sort_entries: true,
                },
                &mut (sdent),
                &mut (snames),
                &mut (sspans),
            ))?;
            assert!(matches!(
                (try_search_flat_striped(
                    &(sfd),
                    &(snames),
                    &((sspans).as_slice()),
                    b"",
                    &([]),
                    &(walk_RootIgnore_empty()),
                    &(walk_DirIgnore_root(false)),
                    &(o_cs),
                    &(e_c),
                    FlatStripeCfg {
                        workers: 4usize,
                        color: false,
                        sink_mode: SinkMode::LineFlush,
                        caps: dflt_caps
                    },
                    &([]),
                    &mut (t_tot),
                    &mut (t_sink),
                    &mut (t_ctx)
                ))?,
                None
            ));
            let mut c_out: Option<ParDirOutcome> = (try_search_flat_striped(
                &(sfd),
                &(snames),
                &((sspans).as_slice()),
                b"",
                &([]),
                &(walk_RootIgnore_empty()),
                &(walk_DirIgnore_root(false)),
                &(o_cs),
                &(e_c),
                FlatStripeCfg {
                    workers: umax,
                    color: false,
                    sink_mode: SinkMode::Buffer,
                    caps: dflt_caps,
                },
                &([]),
                &mut (t_tot),
                &mut (t_sink),
                &mut (t_ctx),
            ))?;
            let Some(co) = (c_out) else {
                assert!(false);
                return Ok(());
            };
            assert!(((co.matched && !(co.had_error)) && (co.peak_buffered_bytes == 0usize)));
            assert!(((utf8(&(t_sink)))? == "a.txt:2\nb.txt:1\n"));
            let mut o_hs: Options = (argv_opts(
                &([
                    "-H".to_owned(),
                    "-N".to_owned(),
                    "--sort".to_owned(),
                    "path".to_owned(),
                    "needle".to_owned(),
                ]),
            ))?;
            let mut h_tot: Totals = Totals {
                searches: 0,
                matched_files: 0,
                bytes: 0,
                lines: 0,
                matches: 0,
                bytes_printed: 0,
                elapsed_ns: 0,
            };
            let mut h_sink: Bytes = Vec::<u8>::new();
            let mut h_ctx: Ctx = Ctx_new(0usize, 0usize);
            let mut h_out: Option<ParDirOutcome> = (try_search_flat_striped(
                &(sfd),
                &(snames),
                &((sspans).as_slice()),
                b"",
                &([]),
                &(walk_RootIgnore_empty()),
                &(walk_DirIgnore_root(false)),
                &(o_hs),
                &((Engine_new(&(o_hs)))?),
                FlatStripeCfg {
                    workers: 4usize,
                    color: false,
                    sink_mode: SinkMode::Buffer,
                    caps: dflt_caps,
                },
                &([]),
                &mut (h_tot),
                &mut (h_sink),
                &mut (h_ctx),
            ))?;
            let Some(ho) = (h_out) else {
                assert!(false);
                return Ok(());
            };
            let mut expect_h: String =
                "a.txt:first needle line\na.txt:second needle line\nb.txt:third needle line\n"
                    .to_owned();
            assert!(
                (((ho.matched && !(ho.had_error)) && (ho.peak_buffered_bytes == (expect_h).len()))
                    && ((utf8(&(h_sink)))? == expect_h))
            );
            let mut carry: Bytes = Vec::<u8>::new();
            let mut sink: Bytes = Vec::<u8>::new();
            let mut ctx: Ctx = Ctx_new(0usize, 0usize);
            let mut o_mm: Options =
                (argv_opts(&(["--mmap".to_owned(), "-c".to_owned(), "needle".to_owned()])))?;
            let mut o_nm: Options =
                (argv_opts(&(["--no-mmap".to_owned(), "-c".to_owned(), "needle".to_owned()])))?;
            let mut paint: Paint =
                make_paint((fpath).as_bytes(), &(o_mm), false, file_shape(&(o_mm)));
            assert!(matches!(
                (try_search_huge_mapped_lines(
                    (fpath).as_bytes(),
                    &(o_mm),
                    &(e_c),
                    &(fd),
                    0usize,
                    PathOrigin::Explicit,
                    &mut (carry),
                    &mut (sink),
                    &mut (ctx),
                    &(paint),
                    file_shape(&(o_mm)),
                    SinkMode::Buffer
                ))?,
                None
            ));
            assert!(matches!(
                (try_search_huge_mapped_lines(
                    (fpath).as_bytes(),
                    &(o_mm),
                    &(e_c),
                    &(fd),
                    (HUGE - 1usize),
                    PathOrigin::Explicit,
                    &mut (carry),
                    &mut (sink),
                    &mut (ctx),
                    &(paint),
                    file_shape(&(o_mm)),
                    SinkMode::Buffer
                ))?,
                None
            ));
            assert!(matches!(
                (try_search_huge_mapped_lines(
                    (fpath).as_bytes(),
                    &(o_mm),
                    &(e_c),
                    &(fd),
                    (MMAP_STREAM_MAX + 1usize),
                    PathOrigin::Explicit,
                    &mut (carry),
                    &mut (sink),
                    &mut (ctx),
                    &(paint),
                    file_shape(&(o_mm)),
                    SinkMode::Buffer
                ))?,
                None
            ));
            assert!(matches!(
                (try_search_huge_mapped_lines(
                    (fpath).as_bytes(),
                    &(o_mm),
                    &(e_c),
                    &(fd),
                    umax,
                    PathOrigin::Explicit,
                    &mut (carry),
                    &mut (sink),
                    &mut (ctx),
                    &(paint),
                    file_shape(&(o_mm)),
                    SinkMode::Buffer
                ))?,
                None
            ));
            assert!(matches!(
                (try_search_huge_mapped_lines(
                    (fpath).as_bytes(),
                    &(o_mm),
                    &(e_c),
                    &(fd),
                    HUGE,
                    PathOrigin::Walked,
                    &mut (carry),
                    &mut (sink),
                    &mut (ctx),
                    &(paint),
                    file_shape(&(o_mm)),
                    SinkMode::Buffer
                ))?,
                None
            ));
            assert!(matches!(
                (try_search_huge_mapped_lines(
                    (fpath).as_bytes(),
                    &(o_nm),
                    &(e_c),
                    &(fd),
                    HUGE,
                    PathOrigin::Explicit,
                    &mut (carry),
                    &mut (sink),
                    &mut (ctx),
                    &(paint),
                    file_shape(&(o_nm)),
                    SinkMode::Buffer
                ))?,
                None
            ));
            let mut hpath: String = std_path_join(&(root), "huge_late.bin");
            let mut hbuf: Bytes = Vec::<u8>::with_capacity((HUGE + 131_072usize));
            (hbuf).extend_from_slice(b"first needle line\n");
            while ((hbuf).len() < (HUGE / 2usize)) {
                (hbuf).extend_from_slice((filler).as_bytes());
            }
            (hbuf).extend_from_slice(b"before\x00needle after nul\n");
            while ((hbuf).len() < (HUGE + 65_536usize)) {
                (hbuf).extend_from_slice((filler).as_bytes());
            }
            let mut wf2: std_os_Fd = (std_sys_Fs_open(&(hpath), std_sys_OpenHow::Truncate))?;
            defer!(std_os_close_quiet(wf2.clone()));
            (std_sys_Fs_write_all(wf2.clone(), (hbuf).as_slice()))?;
            let (hm_c, om_c) = (explicit_huge_run(
                &(hpath),
                &(vec!["--mmap".to_owned(), "-c".to_owned(), "needle".to_owned()]),
                1usize,
            ))?;
            let (hn_c, on_c) = (explicit_huge_run(
                &(hpath),
                &(vec!["--no-mmap".to_owned(), "-c".to_owned(), "needle".to_owned()]),
                1usize,
            ))?;
            assert!(((hm_c.matched == hn_c.matched) && (om_c == on_c)));
            let (hm_hb, om_hb) = (explicit_huge_run(
                &(hpath),
                &(vec!["--mmap".to_owned(), "-n".to_owned(), "needle".to_owned()]),
                1usize,
            ))?;
            let (hn_hb, on_hb) = (explicit_huge_run(
                &(hpath),
                &(vec!["--no-mmap".to_owned(), "-n".to_owned(), "needle".to_owned()]),
                1usize,
            ))?;
            assert!(
                (((hm_hb.matched == hn_hb.matched) && (om_hb == on_hb))
                    && ((om_hb).len() > 0usize))
            );
            let (hm_h, om_h) = (explicit_huge_run(
                &(hpath),
                &(vec![
                    "--mmap".to_owned(),
                    "-a".to_owned(),
                    "-n".to_owned(),
                    "needle".to_owned(),
                ]),
                1usize,
            ))?;
            let (hn_h, on_h) = (explicit_huge_run(
                &(hpath),
                &(vec![
                    "--no-mmap".to_owned(),
                    "-a".to_owned(),
                    "-n".to_owned(),
                    "needle".to_owned(),
                ]),
                1usize,
            ))?;
            assert!(((hm_h.matched == hn_h.matched) && (om_h == on_h)));
        }
    };
    Ok(())
}

// apps/bgrep/parallel_tests.blood:2453
/// flat_stripe enforces human-mode reorder cap, drops rejected buffers, and matches serial output
#[test]
fn test_parallel_tests_2453() -> Result<(), TestError> {
    if (std_os_windows() || (std_os_target_os() == 3u8)) {
        return Ok(());
    };
    {
        let _layers = layer(
            "walk.DarwinBulkSys,std.sys.SystemProcess,std.sys.SystemFs,std.os.Libc,FakePipe,std.tasks.Tasks.Deterministic",
        );
        {
            let mut root: String =
                (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_w3cap".to_owned()))?;
            defer!(t_cleanup(&(root)));
            let mut ddir: String = std_path_join(&(root), "dense");
            (std_sys_Fs_make_dir_all(&(ddir)))?;
            let mut xdir: String = std_path_join(&(root), "unit");
            (std_sys_Fs_make_dir_all(&(xdir)))?;
            let mut xchunk: Bytes = Vec::<u8>::with_capacity(CHUNK);
            while ((xchunk).len() < CHUNK) {
                (xchunk).extend_from_slice(b"x\n");
            }
            let mut xf: std_os_Fd = (std_sys_Fs_open(
                &(std_path_join(&(xdir), "x.txt")),
                std_sys_OpenHow::Truncate,
            ))?;
            defer!(std_os_close_quiet(xf.clone()));
            (std_sys_Fs_write_all(xf.clone(), (xchunk).as_slice()))?;
            let mut nf: std_os_Fd = (std_sys_Fs_open(
                &(std_path_join(&(xdir), "nul.bin")),
                std_sys_OpenHow::Truncate,
            ))?;
            defer!(std_os_close_quiet(nf.clone()));
            let mut pad: String =
                "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcde\n".to_owned();
            let mut pad_blk: Bytes = Vec::<u8>::with_capacity(CHUNK);
            while ((pad_blk).len() < CHUNK) {
                (pad_blk).extend_from_slice((pad).as_bytes());
            }
            (std_sys_Fs_write_all(nf.clone(), b"early x match\n"))?;
            (std_sys_Fs_write_all(nf.clone(), (pad_blk).as_slice()))?;
            (std_sys_Fs_write_all(nf.clone(), b"late\x00nul\n"))?;
            let mut xfd: std_os_DirFd =
                (open_dir_cstr(&(make_cstr_bytes((xdir).as_bytes())), true))?;
            defer!(std_os_DirFd_close_quiet(xfd.clone()));
            let mut xnames: Bytes = Vec::<u8>::new();
            (xnames).extend_from_slice(b"x.txt");
            (xnames).push(0u8);
            let mut nul_off: u32 = ((xnames).len() as u32);
            (xnames).extend_from_slice(b"nul.bin");
            (xnames).push(0u8);
            let mut sp_x: walk_RawDirItem = walk_RawDirItem {
                off: 0u32,
                len: 5u32,
                kind: std_sys_FileKind::File,
                meta: walk_BulkMeta {
                    present: false,
                    size: CHUNK,
                    mode: 0u16,
                    disk: 0usize,
                    mtime_ns: 0i64,
                },
                hidden: false,
                ino: 0usize,
            };
            let mut nul_sz: usize = ((14usize + (pad_blk).len()) + 9usize);
            let mut sp_n: walk_RawDirItem = walk_RawDirItem {
                off: nul_off,
                len: 7u32,
                kind: std_sys_FileKind::File,
                meta: walk_BulkMeta {
                    present: false,
                    size: nul_sz,
                    mode: 0u16,
                    disk: 0usize,
                    mtime_ns: 0i64,
                },
                hidden: false,
                ino: 0usize,
            };
            let mut long_pfx: Bytes = Vec::<u8>::with_capacity(200usize);
            for _ in 0usize..199usize {
                (long_pfx).push(b'p');
            }
            (long_pfx).push(b'/');
            let mut o_x: Options = (argv_opts(
                &([
                    "-H".to_owned(),
                    "-N".to_owned(),
                    "-F".to_owned(),
                    "x".to_owned(),
                ]),
            ))?;
            let mut e_x: Engine = (Engine_new(&(o_x)))?;
            let mut used_u: std_sync_Atomic<usize> = std_sync_Atomic_new(0usize);
            let mut peak_u: std_sync_Atomic<usize> = std_sync_Atomic_new(0usize);
            let mut rbuf: Bytes = Vec::<u8>::new();
            let mut pbuf: Bytes = Vec::<u8>::new();
            let mut rx: FlatStripeOut = run_flat_stripe_one(
                &(xfd),
                &(xnames),
                sp_x,
                FlatStripe {
                    file_idx: 0usize,
                    start: 0usize,
                    end: CHUNK,
                },
                &(used_u),
                &(peak_u),
                8192usize,
                &((long_pfx).as_slice()),
                FlatStripeMode::Human,
                &(o_x),
                &(e_x),
                &mut (rbuf),
                &mut (pbuf),
            );
            assert!(((rx.err == COUNT_RANGE_FALLBACK) && ((rx.out).len() == 0usize)));
            assert!(
                (((used_u).load(std_sync_Ordering::Acquire) == 0usize)
                    && ((peak_u).load(std_sync_Ordering::Acquire) == 0usize))
            );
            let mut rn: FlatStripeOut = run_flat_stripe_one(
                &(xfd),
                &(xnames),
                sp_n,
                FlatStripe {
                    file_idx: 1usize,
                    start: 0usize,
                    end: nul_sz,
                },
                &(used_u),
                &(peak_u),
                8192usize,
                b"",
                FlatStripeMode::Human,
                &(o_x),
                &(e_x),
                &mut (rbuf),
                &mut (pbuf),
            );
            assert!(((rn.err == COUNT_RANGE_FALLBACK) && ((rn.out).len() == 0usize)));
            assert!((std_sync_Atomic_into_inner(used_u.clone()) == 0usize));
            let mut pk_u: usize = std_sync_Atomic_into_inner(peak_u.clone());
            assert!(((pk_u > 0usize) && (pk_u <= 8192usize)));
            let mut hit_blk: Bytes = Vec::<u8>::with_capacity(65_536usize);
            for _ in 0usize..1024usize {
                (hit_blk).extend_from_slice(
                    b"DENSE_HIT payload=0123456789abcdef0123456789abcdef0123456789ab\n",
                );
            }
            let mut da: std_os_Fd = (std_sys_Fs_open(
                &(std_path_join(&(ddir), "a.txt")),
                std_sys_OpenHow::Truncate,
            ))?;
            defer!(std_os_close_quiet(da.clone()));
            (std_sys_Fs_write_all(da.clone(), (hit_blk).as_slice()))?;
            for _ in 0usize..33usize {
                (std_sys_Fs_write_all(da.clone(), (pad_blk).as_slice()))?;
            }
            (std_sys_Fs_write_all(da.clone(), (hit_blk).as_slice()))?;
            for _ in 0usize..33usize {
                (std_sys_Fs_write_all(da.clone(), (pad_blk).as_slice()))?;
            }
            let mut db: std_os_Fd = (std_sys_Fs_open(
                &(std_path_join(&(ddir), "b.txt")),
                std_sys_OpenHow::Truncate,
            ))?;
            defer!(std_os_close_quiet(db.clone()));
            (std_sys_Fs_write_all(db.clone(), b"DENSE_HIT single sparse stripe 0\n"))?;
            for _ in 0usize..33usize {
                (std_sys_Fs_write_all(db.clone(), (pad_blk).as_slice()))?;
            }
            (std_sys_Fs_write_all(db.clone(), (hit_blk).as_slice()))?;
            for _ in 0usize..33usize {
                (std_sys_Fs_write_all(db.clone(), (pad_blk).as_slice()))?;
            }
            let mut opts_d: Options = (argv_opts(
                &([
                    "-H".to_owned(),
                    "-N".to_owned(),
                    "--sort".to_owned(),
                    "path".to_owned(),
                    "-F".to_owned(),
                    "DENSE_HIT".to_owned(),
                ]),
            ))?;
            let (_, _, t_seq, out_seq): (bool, bool, Totals, String) =
                (run_seq_dir(&(ddir), &(opts_d), false))?;
            assert!(((out_seq).len() > 65_536usize));
            let mut tight: ReorderCaps = ReorderCaps {
                soft_cap: 4096usize,
                hard_cap: 8192usize,
                flush_bytes: 4096usize,
            };
            let mut t_par: Totals = Totals {
                searches: 0,
                matched_files: 0,
                bytes: 0,
                lines: 0,
                matches: 0,
                bytes_printed: 0,
                elapsed_ns: 0,
            };
            let mut sink_par: Bytes = Vec::<u8>::new();
            let mut ctx_par: Ctx = Ctx_new(0usize, 0usize);
            let mut res: ParDirOutcome = (par_search_dir_with_caps(
                (ddir).as_bytes(),
                RootPrefix::Keep,
                &(None),
                &([]),
                &(opts_d),
                &((Engine_new(&(opts_d)))?),
                false,
                4usize,
                tight,
                SinkMode::Buffer,
                &mut (t_par),
                &mut (sink_par),
                &mut (ctx_par),
            ))?;
            assert!((res.matched && !(res.had_error)));
            assert!((res.peak_buffered_bytes <= 8192usize));
            assert!(totals_eq(t_par, t_seq));
            assert!(((utf8(&(sink_par)))? == out_seq));
        }
    };
    Ok(())
}

// apps/bgrep/parallel_tests.blood:2536
/// w4 try_search_walked_mapped guards, copy_options, and walked mmap vs no-mmap parity
#[test]
fn test_parallel_tests_2536() -> Result<(), TestError> {
    if (std_os_windows() || (std_os_target_os() == 3u8)) {
        return Ok(());
    };
    {
        let _layers = layer(
            "walk.DarwinBulkSys,std.sys.SystemProcess,std.sys.SystemFs,std.os.Libc,FakePipe,std.tasks.Tasks.Deterministic",
        );
        {
            let mut root: String =
                (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_w4wm".to_owned()))?;
            defer!(t_cleanup(&(root)));
            let mut wdir: String = std_path_join(&(root), "walk");
            (std_sys_Fs_make_dir_all(&(wdir)))?;
            let mut hpath: String = std_path_join(&(wdir), "blob.bin");
            let mut filler: String =
                "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcde\n".to_owned();
            assert!(((filler).len() == 64usize));
            let mut hbuf: Bytes = Vec::<u8>::with_capacity((HUGE + 256usize));
            (hbuf).extend_from_slice(b"top NEEDLE_MMAP_W4 line\n");
            for _ in 0usize..16_384usize {
                (hbuf).extend_from_slice((filler).as_bytes());
            }
            (hbuf).extend_from_slice(b"mid\x00NEEDLE_MMAP_W4 after nul\n");
            for _ in 0usize..16_385usize {
                (hbuf).extend_from_slice((filler).as_bytes());
            }
            (hbuf).extend_from_slice(b"tail NEEDLE_MMAP_W4 no nl");
            let mut hlen: usize = (hbuf).len();
            assert!((hlen == (HUGE + 142usize)));
            {
                let mut hf_w: std_os_Fd = (std_sys_Fs_open(&(hpath), std_sys_OpenHow::Truncate))?;
                defer!(std_os_close_quiet(hf_w.clone()));
                (std_sys_Fs_write_all(hf_w.clone(), (hbuf).as_slice()))?;
            };
            let mut spath: String = std_path_join(&(wdir), "small.txt");
            {
                let mut sf_w: std_os_Fd = (std_sys_Fs_open(&(spath), std_sys_OpenHow::Truncate))?;
                defer!(std_os_close_quiet(sf_w.clone()));
                (std_sys_Fs_write_all(sf_w.clone(), b"companion NEEDLE_MMAP_W4 line\n"))?;
            };
            let mut hfd: std_os_Fd = (std_sys_Fs_open(&(hpath), std_sys_OpenHow::Read))?;
            defer!(std_os_close_quiet(hfd.clone()));
            let mut sfd: std_os_Fd = (std_sys_Fs_open(&(spath), std_sys_OpenHow::Read))?;
            defer!(std_os_close_quiet(sfd.clone()));
            let mut base_o: Options = (argv_opts(
                &([
                    "-a".to_owned(),
                    "-c".to_owned(),
                    "-F".to_owned(),
                    "NEEDLE_MMAP_W4".to_owned(),
                ]),
            ))?;
            base_o.walk_mmap = true;
            assert!(matches!(base_o.encoding, Encoding::Auto));
            let mut cloned_t: Options = copy_options(&(base_o));
            assert!(cloned_t.walk_mmap);
            let mut base_f: Options = copy_options(&(base_o));
            base_f.walk_mmap = false;
            assert!(!((copy_options(&(base_f))).walk_mmap));
            let mut base_h: Options = (argv_opts(
                &([
                    "-a".to_owned(),
                    "-n".to_owned(),
                    "-F".to_owned(),
                    "NEEDLE_MMAP_W4".to_owned(),
                ]),
            ))?;
            base_h.walk_mmap = true;
            let mut e: Engine = (Engine_new(&(base_o)))?;
            let mut e_h: Engine = (Engine_new(&(base_h)))?;
            let mut hp_v: Vec<u8> = (hpath).as_bytes().to_vec();
            let mut hp: &[u8] = (hp_v).as_slice();
            let mut sp_v: Vec<u8> = (spath).as_bytes().to_vec();
            let mut sp: &[u8] = (sp_v).as_slice();
            let mut carry: Bytes = Vec::<u8>::new();
            let mut sink: Bytes = Vec::<u8>::new();
            let mut ctx: Ctx = Ctx_new(0usize, 0usize);
            let mut sh: Shape = file_shape(&(base_o));
            let mut paint: Paint = make_paint(hp, &(base_o), false, sh);
            let mut sh_h: Shape = file_shape(&(base_h));
            let mut paint_h: Paint = make_paint(hp, &(base_h), false, sh_h);
            let mut paint_h_color: Paint = make_paint(hp, &(base_h), true, sh_h);
            let mut on_linux: bool = std_os_linux();
            let mut exp_c3: Bytes = Vec::<u8>::new();
            (exp_c3).extend_from_slice((hpath).as_bytes());
            (exp_c3).extend_from_slice(b":3\n");
            let mut exp_c2: Bytes = Vec::<u8>::new();
            (exp_c2).extend_from_slice((hpath).as_bytes());
            (exp_c2).extend_from_slice(b":2\n");
            let mut exp_h: Bytes = Vec::<u8>::new();
            (exp_h).extend_from_slice((hpath).as_bytes());
            (exp_h).extend_from_slice(b":1:top NEEDLE_MMAP_W4 line\n");
            (exp_h).extend_from_slice((hpath).as_bytes());
            (exp_h).extend_from_slice(b":16386:mid\x00NEEDLE_MMAP_W4 after nul\n");
            (exp_h).extend_from_slice((hpath).as_bytes());
            (exp_h).extend_from_slice(b":32772:tail NEEDLE_MMAP_W4 no nl\n");
            (carry).clear();
            (sink).clear();
            assert!((((hfd).lseek(0i64, sys::SEEK_SET))? == 0usize));
            let mut pos_c: Option<FileHit> = (try_search_walked_mapped(
                hp,
                &(base_o),
                &(e),
                &(hfd),
                hlen,
                &mut (carry),
                &mut (sink),
                &mut (ctx),
                &(paint),
                sh,
                SinkMode::Buffer,
            ))?;
            if on_linux {
                match pos_c {
                    Some(hit) => {
                        assert!(
                            ((hit.matched && (hit.matched_lines == 3usize))
                                && (hit.searched == hlen))
                        )
                    }
                    None => {
                        assert!(false)
                    }
                };
                assert!(std_bytes_eq(&((sink).as_slice()), &((exp_c3).as_slice())));
            } else {
                assert!(
                    (((matches!(pos_c, None)) && ((sink).len() == 0usize))
                        && ((carry).len() == 0usize))
                );
            };
            let mut o_enc_none: Options = copy_options(&(base_o));
            o_enc_none.encoding = Encoding::None;
            (carry).clear();
            (sink).clear();
            assert!((((hfd).lseek(0i64, sys::SEEK_SET))? == 0usize));
            let mut pos_en: Option<FileHit> = (try_search_walked_mapped(
                hp,
                &(o_enc_none),
                &(e),
                &(hfd),
                hlen,
                &mut (carry),
                &mut (sink),
                &mut (ctx),
                &(paint),
                sh,
                SinkMode::Buffer,
            ))?;
            if on_linux {
                match pos_en {
                    Some(hit) => {
                        assert!(
                            ((hit.matched && (hit.matched_lines == 3usize))
                                && (hit.searched == hlen))
                        )
                    }
                    None => {
                        assert!(false)
                    }
                };
                assert!(std_bytes_eq(&((sink).as_slice()), &((exp_c3).as_slice())));
            } else {
                assert!(
                    (((matches!(pos_en, None)) && ((sink).len() == 0usize))
                        && ((carry).len() == 0usize))
                );
            };
            (carry).clear();
            (sink).clear();
            assert!((((hfd).lseek(0i64, sys::SEEK_SET))? == 0usize));
            let mut pos_h: Option<FileHit> = (try_search_walked_mapped(
                hp,
                &(base_h),
                &(e_h),
                &(hfd),
                hlen,
                &mut (carry),
                &mut (sink),
                &mut (ctx),
                &(paint_h),
                sh_h,
                SinkMode::Buffer,
            ))?;
            if on_linux {
                match pos_h {
                    Some(hit) => {
                        assert!(
                            ((hit.matched && (hit.matched_lines == 3usize))
                                && (hit.searched == hlen))
                        )
                    }
                    None => {
                        assert!(false)
                    }
                };
                assert!(std_bytes_eq(&((sink).as_slice()), &((exp_h).as_slice())));
            } else {
                assert!(
                    (((matches!(pos_h, None)) && ((sink).len() == 0usize))
                        && ((carry).len() == 0usize))
                );
            };
            (carry).clear();
            (sink).clear();
            assert!((((hfd).lseek(0i64, sys::SEEK_SET))? == 0usize));
            let mut pos_lo: Option<FileHit> = (try_search_walked_mapped(
                hp,
                &(base_o),
                &(e),
                &(hfd),
                HUGE,
                &mut (carry),
                &mut (sink),
                &mut (ctx),
                &(paint),
                sh,
                SinkMode::Buffer,
            ))?;
            if on_linux {
                match pos_lo {
                    Some(hit) => {
                        assert!(
                            ((hit.matched && (hit.matched_lines == 2usize))
                                && (hit.searched == HUGE))
                        )
                    }
                    None => {
                        assert!(false)
                    }
                };
                assert!(std_bytes_eq(&((sink).as_slice()), &((exp_c2).as_slice())));
            } else {
                assert!(
                    (((matches!(pos_lo, None)) && ((sink).len() == 0usize))
                        && ((carry).len() == 0usize))
                );
            };
            (carry).clear();
            (sink).clear();
            assert!((((hfd).lseek(0i64, sys::SEEK_SET))? == 0usize));
            let mut pos_iw: Option<FileHit> = (search_mapped_lines_inner(
                hp,
                &(base_o),
                &(e),
                &(hfd),
                hlen,
                PathOrigin::Walked,
                &mut (carry),
                &mut (sink),
                &mut (ctx),
                &(paint),
                sh,
                SinkMode::Buffer,
            ))?;
            if on_linux {
                match pos_iw {
                    Some(hit) => {
                        assert!(
                            ((hit.matched && (hit.matched_lines == 3usize))
                                && (hit.searched == hlen))
                        )
                    }
                    None => {
                        assert!(false)
                    }
                };
                assert!(std_bytes_eq(&((sink).as_slice()), &((exp_c3).as_slice())));
            } else {
                assert!(
                    (((matches!(pos_iw, None)) && ((sink).len() == 0usize))
                        && ((carry).len() == 0usize))
                );
            };
            let mut o_exp_mm: Options = copy_options(&(base_o));
            o_exp_mm.mmap = MmapMode::Always;
            (carry).clear();
            (sink).clear();
            assert!((((hfd).lseek(0i64, sys::SEEK_SET))? == 0usize));
            let mut pos_ie: Option<FileHit> = (search_mapped_lines_inner(
                hp,
                &(o_exp_mm),
                &(e),
                &(hfd),
                hlen,
                PathOrigin::Explicit,
                &mut (carry),
                &mut (sink),
                &mut (ctx),
                &(paint),
                sh,
                SinkMode::Buffer,
            ))?;
            match pos_ie {
                Some(hit) => {
                    assert!(
                        ((hit.matched && (hit.matched_lines == 3usize)) && (hit.searched == hlen))
                    )
                }
                None => {
                    assert!(false)
                }
            };
            assert!(std_bytes_eq(&((sink).as_slice()), &((exp_c3).as_slice())));
            let mut o_notext: Options = copy_options(&(base_o));
            o_notext.text = false;
            let mut o_h_notext: Options = copy_options(&(base_h));
            o_h_notext.text = false;
            let mut o_bin: Options = copy_options(&(base_o));
            o_bin.binary = true;
            let mut o_ml: Options = copy_options(&(base_o));
            o_ml.multiline = true;
            let mut o_nd: Options = copy_options(&(base_o));
            o_nd.null_data = true;
            let mut o_js: Options = copy_options(&(base_o));
            o_js.json = true;
            let mut o_st: Options = copy_options(&(base_o));
            o_st.stats = true;
            let mut o_h_om: Options = copy_options(&(base_h));
            o_h_om.only_matching = true;
            let mut o_h_crlf: Options = copy_options(&(base_h));
            o_h_crlf.crlf = true;
            let mut empty_req: TrigramReq = TrigramReq {
                desc: 0u32,
                bit: 0u32,
                slot: 0u8,
            };
            let mut empty_plan: FragmentPlan = FragmentPlan {
                is_and: true,
                count: 0u8,
                reqs: [empty_req; 8],
            };
            let mut o_frag: Options = copy_options(&(base_o));
            o_frag.fragments = Some(FragmentCache {
                path: "".to_owned(),
                root: DevIno {
                    dev: 1usize,
                    ino: 1usize,
                },
                plan: empty_plan,
                before: 100usize,
                written: 0usize,
                header_before: 0usize,
                row_count: 0usize,
                table_len: 0usize,
                table_mask: 0usize,
                rows_off: 0usize,
                dir_section_off: 0usize,
                dir_snap_ok: false,
                dir_filter_sig: 0usize,
                dir_has_loaded: false,
                dir_count: 0usize,
                dir_table_len: 0usize,
                dir_table_mask: 0usize,
                dir_blob_off: 0usize,
                dir_blob_end: 0usize,
                active_slot_count: 0u32,
                active_descs: [0u32; 8],
                evicted_mask: 0u16,
                has_loaded: false,
            });
            let mut o_enc_utf8: Options = copy_options(&(base_o));
            o_enc_utf8.encoding = Encoding::Utf8;
            let mut o_enc_u16: Options = copy_options(&(base_o));
            o_enc_u16.encoding = Encoding::Utf16;
            let mut o_enc_u16le: Options = copy_options(&(base_o));
            o_enc_u16le.encoding = Encoding::Utf16Le;
            let mut o_enc_u16be: Options = copy_options(&(base_o));
            o_enc_u16be.encoding = Encoding::Utf16Be;
            let mut o_enc_lat1: Options = copy_options(&(base_o));
            o_enc_lat1.encoding = Encoding::Latin1;
            let mut o_enc_w1252: Options = copy_options(&(base_o));
            o_enc_w1252.encoding = Encoding::Windows1252;
            let mut umax: usize = usize::MAX;
            (carry).clear();
            (sink).clear();
            assert!((((hfd).lseek(0i64, sys::SEEK_SET))? == 0usize));
            assert!(
                ((((matches!(
                    (try_search_walked_mapped(
                        hp,
                        &(base_f),
                        &(e),
                        &(hfd),
                        hlen,
                        &mut (carry),
                        &mut (sink),
                        &mut (ctx),
                        &(paint),
                        sh,
                        SinkMode::Buffer
                    ))?,
                    None
                )) && ((sink).len() == 0usize))
                    && ((carry).len() == 0usize))
                    && (((hfd).lseek(0i64, sys::SEEK_CUR))? == 0usize))
            );
            assert!(
                ((((matches!(
                    (try_search_walked_mapped(
                        hp,
                        &(o_notext),
                        &(e),
                        &(hfd),
                        hlen,
                        &mut (carry),
                        &mut (sink),
                        &mut (ctx),
                        &(paint),
                        sh,
                        SinkMode::Buffer
                    ))?,
                    None
                )) && ((sink).len() == 0usize))
                    && ((carry).len() == 0usize))
                    && (((hfd).lseek(0i64, sys::SEEK_CUR))? == 0usize))
            );
            assert!(
                ((((matches!(
                    (try_search_walked_mapped(
                        hp,
                        &(o_h_notext),
                        &(e_h),
                        &(hfd),
                        hlen,
                        &mut (carry),
                        &mut (sink),
                        &mut (ctx),
                        &(paint_h),
                        sh_h,
                        SinkMode::Buffer
                    ))?,
                    None
                )) && ((sink).len() == 0usize))
                    && ((carry).len() == 0usize))
                    && (((hfd).lseek(0i64, sys::SEEK_CUR))? == 0usize))
            );
            assert!(
                ((((matches!(
                    (try_search_walked_mapped(
                        hp,
                        &(o_bin),
                        &(e),
                        &(hfd),
                        hlen,
                        &mut (carry),
                        &mut (sink),
                        &mut (ctx),
                        &(paint),
                        sh,
                        SinkMode::Buffer
                    ))?,
                    None
                )) && ((sink).len() == 0usize))
                    && ((carry).len() == 0usize))
                    && (((hfd).lseek(0i64, sys::SEEK_CUR))? == 0usize))
            );
            assert!(
                ((((matches!(
                    (try_search_walked_mapped(
                        hp,
                        &(o_ml),
                        &(e),
                        &(hfd),
                        hlen,
                        &mut (carry),
                        &mut (sink),
                        &mut (ctx),
                        &(paint),
                        sh,
                        SinkMode::Buffer
                    ))?,
                    None
                )) && ((sink).len() == 0usize))
                    && ((carry).len() == 0usize))
                    && (((hfd).lseek(0i64, sys::SEEK_CUR))? == 0usize))
            );
            assert!(
                ((((matches!(
                    (try_search_walked_mapped(
                        hp,
                        &(o_nd),
                        &(e),
                        &(hfd),
                        hlen,
                        &mut (carry),
                        &mut (sink),
                        &mut (ctx),
                        &(paint),
                        sh,
                        SinkMode::Buffer
                    ))?,
                    None
                )) && ((sink).len() == 0usize))
                    && ((carry).len() == 0usize))
                    && (((hfd).lseek(0i64, sys::SEEK_CUR))? == 0usize))
            );
            assert!(
                ((((matches!(
                    (try_search_walked_mapped(
                        hp,
                        &(o_js),
                        &(e),
                        &(hfd),
                        hlen,
                        &mut (carry),
                        &mut (sink),
                        &mut (ctx),
                        &(paint),
                        sh,
                        SinkMode::Buffer
                    ))?,
                    None
                )) && ((sink).len() == 0usize))
                    && ((carry).len() == 0usize))
                    && (((hfd).lseek(0i64, sys::SEEK_CUR))? == 0usize))
            );
            assert!(
                ((((matches!(
                    (try_search_walked_mapped(
                        hp,
                        &(o_st),
                        &(e),
                        &(hfd),
                        hlen,
                        &mut (carry),
                        &mut (sink),
                        &mut (ctx),
                        &(paint),
                        sh,
                        SinkMode::Buffer
                    ))?,
                    None
                )) && ((sink).len() == 0usize))
                    && ((carry).len() == 0usize))
                    && (((hfd).lseek(0i64, sys::SEEK_CUR))? == 0usize))
            );
            assert!(
                ((((matches!(
                    (try_search_walked_mapped(
                        hp,
                        &(base_o),
                        &(e),
                        &(hfd),
                        hlen,
                        &mut (carry),
                        &mut (sink),
                        &mut (ctx),
                        &(paint),
                        sh,
                        SinkMode::LineFlush
                    ))?,
                    None
                )) && ((sink).len() == 0usize))
                    && ((carry).len() == 0usize))
                    && (((hfd).lseek(0i64, sys::SEEK_CUR))? == 0usize))
            );
            assert!(
                ((((matches!(
                    (try_search_walked_mapped(
                        hp,
                        &(o_frag),
                        &(e),
                        &(hfd),
                        hlen,
                        &mut (carry),
                        &mut (sink),
                        &mut (ctx),
                        &(paint),
                        sh,
                        SinkMode::Buffer
                    ))?,
                    None
                )) && ((sink).len() == 0usize))
                    && ((carry).len() == 0usize))
                    && (((hfd).lseek(0i64, sys::SEEK_CUR))? == 0usize))
            );
            assert!(
                ((((matches!(
                    (try_search_walked_mapped(
                        hp,
                        &(o_enc_utf8),
                        &(e),
                        &(hfd),
                        hlen,
                        &mut (carry),
                        &mut (sink),
                        &mut (ctx),
                        &(paint),
                        sh,
                        SinkMode::Buffer
                    ))?,
                    None
                )) && ((sink).len() == 0usize))
                    && ((carry).len() == 0usize))
                    && (((hfd).lseek(0i64, sys::SEEK_CUR))? == 0usize))
            );
            assert!(
                ((((matches!(
                    (try_search_walked_mapped(
                        hp,
                        &(o_enc_u16),
                        &(e),
                        &(hfd),
                        hlen,
                        &mut (carry),
                        &mut (sink),
                        &mut (ctx),
                        &(paint),
                        sh,
                        SinkMode::Buffer
                    ))?,
                    None
                )) && ((sink).len() == 0usize))
                    && ((carry).len() == 0usize))
                    && (((hfd).lseek(0i64, sys::SEEK_CUR))? == 0usize))
            );
            assert!(
                ((((matches!(
                    (try_search_walked_mapped(
                        hp,
                        &(o_enc_u16le),
                        &(e),
                        &(hfd),
                        hlen,
                        &mut (carry),
                        &mut (sink),
                        &mut (ctx),
                        &(paint),
                        sh,
                        SinkMode::Buffer
                    ))?,
                    None
                )) && ((sink).len() == 0usize))
                    && ((carry).len() == 0usize))
                    && (((hfd).lseek(0i64, sys::SEEK_CUR))? == 0usize))
            );
            assert!(
                ((((matches!(
                    (try_search_walked_mapped(
                        hp,
                        &(o_enc_u16be),
                        &(e),
                        &(hfd),
                        hlen,
                        &mut (carry),
                        &mut (sink),
                        &mut (ctx),
                        &(paint),
                        sh,
                        SinkMode::Buffer
                    ))?,
                    None
                )) && ((sink).len() == 0usize))
                    && ((carry).len() == 0usize))
                    && (((hfd).lseek(0i64, sys::SEEK_CUR))? == 0usize))
            );
            assert!(
                ((((matches!(
                    (try_search_walked_mapped(
                        hp,
                        &(o_enc_lat1),
                        &(e),
                        &(hfd),
                        hlen,
                        &mut (carry),
                        &mut (sink),
                        &mut (ctx),
                        &(paint),
                        sh,
                        SinkMode::Buffer
                    ))?,
                    None
                )) && ((sink).len() == 0usize))
                    && ((carry).len() == 0usize))
                    && (((hfd).lseek(0i64, sys::SEEK_CUR))? == 0usize))
            );
            assert!(
                ((((matches!(
                    (try_search_walked_mapped(
                        hp,
                        &(o_enc_w1252),
                        &(e),
                        &(hfd),
                        hlen,
                        &mut (carry),
                        &mut (sink),
                        &mut (ctx),
                        &(paint),
                        sh,
                        SinkMode::Buffer
                    ))?,
                    None
                )) && ((sink).len() == 0usize))
                    && ((carry).len() == 0usize))
                    && (((hfd).lseek(0i64, sys::SEEK_CUR))? == 0usize))
            );
            assert!(
                ((((matches!(
                    (try_search_walked_mapped(
                        hp,
                        &(base_o),
                        &(e),
                        &(hfd),
                        0usize,
                        &mut (carry),
                        &mut (sink),
                        &mut (ctx),
                        &(paint),
                        sh,
                        SinkMode::Buffer
                    ))?,
                    None
                )) && ((sink).len() == 0usize))
                    && ((carry).len() == 0usize))
                    && (((hfd).lseek(0i64, sys::SEEK_CUR))? == 0usize))
            );
            assert!(
                ((((matches!(
                    (try_search_walked_mapped(
                        hp,
                        &(base_o),
                        &(e),
                        &(hfd),
                        (HUGE - 1usize),
                        &mut (carry),
                        &mut (sink),
                        &mut (ctx),
                        &(paint),
                        sh,
                        SinkMode::Buffer
                    ))?,
                    None
                )) && ((sink).len() == 0usize))
                    && ((carry).len() == 0usize))
                    && (((hfd).lseek(0i64, sys::SEEK_CUR))? == 0usize))
            );
            assert!(
                ((((matches!(
                    (try_search_walked_mapped(
                        hp,
                        &(base_o),
                        &(e),
                        &(hfd),
                        (WALK_MMAP_MAX + 1usize),
                        &mut (carry),
                        &mut (sink),
                        &mut (ctx),
                        &(paint),
                        sh,
                        SinkMode::Buffer
                    ))?,
                    None
                )) && ((sink).len() == 0usize))
                    && ((carry).len() == 0usize))
                    && (((hfd).lseek(0i64, sys::SEEK_CUR))? == 0usize))
            );
            assert!(
                ((((matches!(
                    (try_search_walked_mapped(
                        hp,
                        &(base_o),
                        &(e),
                        &(hfd),
                        umax,
                        &mut (carry),
                        &mut (sink),
                        &mut (ctx),
                        &(paint),
                        sh,
                        SinkMode::Buffer
                    ))?,
                    None
                )) && ((sink).len() == 0usize))
                    && ((carry).len() == 0usize))
                    && (((hfd).lseek(0i64, sys::SEEK_CUR))? == 0usize))
            );
            assert!(
                ((((matches!(
                    (try_search_walked_mapped(
                        hp,
                        &(base_o),
                        &(e),
                        &(hfd),
                        (hlen + 1usize),
                        &mut (carry),
                        &mut (sink),
                        &mut (ctx),
                        &(paint),
                        sh,
                        SinkMode::Buffer
                    ))?,
                    None
                )) && ((sink).len() == 0usize))
                    && ((carry).len() == 0usize))
                    && (((hfd).lseek(0i64, sys::SEEK_CUR))? == 0usize))
            );
            assert!(
                ((((matches!(
                    (try_search_walked_mapped(
                        hp,
                        &(base_o),
                        &(e),
                        &(hfd),
                        (hlen + 4096usize),
                        &mut (carry),
                        &mut (sink),
                        &mut (ctx),
                        &(paint),
                        sh,
                        SinkMode::Buffer
                    ))?,
                    None
                )) && ((sink).len() == 0usize))
                    && ((carry).len() == 0usize))
                    && (((hfd).lseek(0i64, sys::SEEK_CUR))? == 0usize))
            );
            assert!(
                ((((matches!(
                    (try_search_walked_mapped(
                        sp,
                        &(base_o),
                        &(e),
                        &(sfd),
                        HUGE,
                        &mut (carry),
                        &mut (sink),
                        &mut (ctx),
                        &(paint),
                        sh,
                        SinkMode::Buffer
                    ))?,
                    None
                )) && ((sink).len() == 0usize))
                    && ((carry).len() == 0usize))
                    && (((sfd).lseek(0i64, sys::SEEK_CUR))? == 0usize))
            );
            assert!(
                ((((matches!(
                    (try_search_walked_mapped(
                        hp,
                        &(o_h_om),
                        &(e_h),
                        &(hfd),
                        hlen,
                        &mut (carry),
                        &mut (sink),
                        &mut (ctx),
                        &(paint_h),
                        sh_h,
                        SinkMode::Buffer
                    ))?,
                    None
                )) && ((sink).len() == 0usize))
                    && ((carry).len() == 0usize))
                    && (((hfd).lseek(0i64, sys::SEEK_CUR))? == 0usize))
            );
            assert!(
                ((((matches!(
                    (try_search_walked_mapped(
                        hp,
                        &(o_h_crlf),
                        &(e_h),
                        &(hfd),
                        hlen,
                        &mut (carry),
                        &mut (sink),
                        &mut (ctx),
                        &(paint_h),
                        sh_h,
                        SinkMode::Buffer
                    ))?,
                    None
                )) && ((sink).len() == 0usize))
                    && ((carry).len() == 0usize))
                    && (((hfd).lseek(0i64, sys::SEEK_CUR))? == 0usize))
            );
            assert!(
                ((((matches!(
                    (try_search_walked_mapped(
                        hp,
                        &(base_h),
                        &(e_h),
                        &(hfd),
                        hlen,
                        &mut (carry),
                        &mut (sink),
                        &mut (ctx),
                        &(paint_h_color),
                        sh_h,
                        SinkMode::Buffer
                    ))?,
                    None
                )) && ((sink).len() == 0usize))
                    && ((carry).len() == 0usize))
                    && (((hfd).lseek(0i64, sys::SEEK_CUR))? == 0usize))
            );
            assert!(
                (((matches!(
                    (search_mapped_lines_inner(
                        hp,
                        &(base_o),
                        &(e),
                        &(hfd),
                        0usize,
                        PathOrigin::Walked,
                        &mut (carry),
                        &mut (sink),
                        &mut (ctx),
                        &(paint),
                        sh,
                        SinkMode::Buffer
                    ))?,
                    None
                )) && ((sink).len() == 0usize))
                    && ((carry).len() == 0usize))
            );
            assert!(
                (((matches!(
                    (search_mapped_lines_inner(
                        hp,
                        &(base_o),
                        &(e),
                        &(hfd),
                        (HUGE - 1usize),
                        PathOrigin::Walked,
                        &mut (carry),
                        &mut (sink),
                        &mut (ctx),
                        &(paint),
                        sh,
                        SinkMode::Buffer
                    ))?,
                    None
                )) && ((sink).len() == 0usize))
                    && ((carry).len() == 0usize))
            );
            assert!(
                (((matches!(
                    (search_mapped_lines_inner(
                        hp,
                        &(base_o),
                        &(e),
                        &(hfd),
                        (WALK_MMAP_MAX + 1usize),
                        PathOrigin::Walked,
                        &mut (carry),
                        &mut (sink),
                        &mut (ctx),
                        &(paint),
                        sh,
                        SinkMode::Buffer
                    ))?,
                    None
                )) && ((sink).len() == 0usize))
                    && ((carry).len() == 0usize))
            );
            assert!(
                (((matches!(
                    (search_mapped_lines_inner(
                        hp,
                        &(base_o),
                        &(e),
                        &(hfd),
                        (MMAP_STREAM_MAX + 1usize),
                        PathOrigin::Walked,
                        &mut (carry),
                        &mut (sink),
                        &mut (ctx),
                        &(paint),
                        sh,
                        SinkMode::Buffer
                    ))?,
                    None
                )) && ((sink).len() == 0usize))
                    && ((carry).len() == 0usize))
            );
            assert!(
                (((matches!(
                    (search_mapped_lines_inner(
                        hp,
                        &(base_f),
                        &(e),
                        &(hfd),
                        hlen,
                        PathOrigin::Walked,
                        &mut (carry),
                        &mut (sink),
                        &mut (ctx),
                        &(paint),
                        sh,
                        SinkMode::Buffer
                    ))?,
                    None
                )) && ((sink).len() == 0usize))
                    && ((carry).len() == 0usize))
            );
            assert!(
                (((matches!(
                    (search_mapped_lines_inner(
                        hp,
                        &(o_notext),
                        &(e),
                        &(hfd),
                        hlen,
                        PathOrigin::Walked,
                        &mut (carry),
                        &mut (sink),
                        &mut (ctx),
                        &(paint),
                        sh,
                        SinkMode::Buffer
                    ))?,
                    None
                )) && ((sink).len() == 0usize))
                    && ((carry).len() == 0usize))
            );
            assert!(
                (((matches!(
                    (search_mapped_lines_inner(
                        hp,
                        &(o_h_notext),
                        &(e_h),
                        &(hfd),
                        hlen,
                        PathOrigin::Walked,
                        &mut (carry),
                        &mut (sink),
                        &mut (ctx),
                        &(paint_h),
                        sh_h,
                        SinkMode::Buffer
                    ))?,
                    None
                )) && ((sink).len() == 0usize))
                    && ((carry).len() == 0usize))
            );
            assert!(
                (((matches!(
                    (search_mapped_lines_inner(
                        hp,
                        &(o_frag),
                        &(e),
                        &(hfd),
                        hlen,
                        PathOrigin::Walked,
                        &mut (carry),
                        &mut (sink),
                        &mut (ctx),
                        &(paint),
                        sh,
                        SinkMode::Buffer
                    ))?,
                    None
                )) && ((sink).len() == 0usize))
                    && ((carry).len() == 0usize))
            );
            assert!(
                (((matches!(
                    (search_mapped_lines_inner(
                        hp,
                        &(o_bin),
                        &(e),
                        &(hfd),
                        hlen,
                        PathOrigin::Walked,
                        &mut (carry),
                        &mut (sink),
                        &mut (ctx),
                        &(paint),
                        sh,
                        SinkMode::Buffer
                    ))?,
                    None
                )) && ((sink).len() == 0usize))
                    && ((carry).len() == 0usize))
            );
            assert!(
                (((matches!(
                    (search_mapped_lines_inner(
                        hp,
                        &(o_ml),
                        &(e),
                        &(hfd),
                        hlen,
                        PathOrigin::Walked,
                        &mut (carry),
                        &mut (sink),
                        &mut (ctx),
                        &(paint),
                        sh,
                        SinkMode::Buffer
                    ))?,
                    None
                )) && ((sink).len() == 0usize))
                    && ((carry).len() == 0usize))
            );
            assert!(
                (((matches!(
                    (search_mapped_lines_inner(
                        hp,
                        &(o_nd),
                        &(e),
                        &(hfd),
                        hlen,
                        PathOrigin::Walked,
                        &mut (carry),
                        &mut (sink),
                        &mut (ctx),
                        &(paint),
                        sh,
                        SinkMode::Buffer
                    ))?,
                    None
                )) && ((sink).len() == 0usize))
                    && ((carry).len() == 0usize))
            );
            assert!(
                (((matches!(
                    (search_mapped_lines_inner(
                        hp,
                        &(o_js),
                        &(e),
                        &(hfd),
                        hlen,
                        PathOrigin::Walked,
                        &mut (carry),
                        &mut (sink),
                        &mut (ctx),
                        &(paint),
                        sh,
                        SinkMode::Buffer
                    ))?,
                    None
                )) && ((sink).len() == 0usize))
                    && ((carry).len() == 0usize))
            );
            assert!(
                (((matches!(
                    (search_mapped_lines_inner(
                        hp,
                        &(o_st),
                        &(e),
                        &(hfd),
                        hlen,
                        PathOrigin::Walked,
                        &mut (carry),
                        &mut (sink),
                        &mut (ctx),
                        &(paint),
                        sh,
                        SinkMode::Buffer
                    ))?,
                    None
                )) && ((sink).len() == 0usize))
                    && ((carry).len() == 0usize))
            );
            assert!(
                (((matches!(
                    (search_mapped_lines_inner(
                        hp,
                        &(base_o),
                        &(e),
                        &(hfd),
                        hlen,
                        PathOrigin::Walked,
                        &mut (carry),
                        &mut (sink),
                        &mut (ctx),
                        &(paint),
                        sh,
                        SinkMode::LineFlush
                    ))?,
                    None
                )) && ((sink).len() == 0usize))
                    && ((carry).len() == 0usize))
            );
            assert!(
                (((matches!(
                    (search_mapped_lines_inner(
                        hp,
                        &(o_enc_u16le),
                        &(e),
                        &(hfd),
                        hlen,
                        PathOrigin::Walked,
                        &mut (carry),
                        &mut (sink),
                        &mut (ctx),
                        &(paint),
                        sh,
                        SinkMode::Buffer
                    ))?,
                    None
                )) && ((sink).len() == 0usize))
                    && ((carry).len() == 0usize))
            );
            assert!(
                (((matches!(
                    (search_mapped_lines_inner(
                        hp,
                        &(o_h_om),
                        &(e_h),
                        &(hfd),
                        hlen,
                        PathOrigin::Walked,
                        &mut (carry),
                        &mut (sink),
                        &mut (ctx),
                        &(paint_h),
                        sh_h,
                        SinkMode::Buffer
                    ))?,
                    None
                )) && ((sink).len() == 0usize))
                    && ((carry).len() == 0usize))
            );
            assert!(
                ((((matches!(
                    (search_mapped_lines_inner(
                        hp,
                        &(base_o),
                        &(e),
                        &(hfd),
                        (hlen + 4096usize),
                        PathOrigin::Walked,
                        &mut (carry),
                        &mut (sink),
                        &mut (ctx),
                        &(paint),
                        sh,
                        SinkMode::Buffer
                    ))?,
                    None
                )) && ((sink).len() == 0usize))
                    && ((carry).len() == 0usize))
                    && (((hfd).lseek(0i64, sys::SEEK_CUR))? == 0usize))
            );
            let mut o_exp_nm: Options = copy_options(&(base_o));
            o_exp_nm.mmap = MmapMode::Never;
            let mut o_exp_auto: Options = copy_options(&(base_o));
            o_exp_auto.mmap = MmapMode::Auto;
            assert!(
                (((matches!(
                    (search_mapped_lines_inner(
                        hp,
                        &(o_exp_nm),
                        &(e),
                        &(hfd),
                        hlen,
                        PathOrigin::Explicit,
                        &mut (carry),
                        &mut (sink),
                        &mut (ctx),
                        &(paint),
                        sh,
                        SinkMode::Buffer
                    ))?,
                    None
                )) && ((sink).len() == 0usize))
                    && ((carry).len() == 0usize))
            );
            assert!(
                (((matches!(
                    (search_mapped_lines_inner(
                        hp,
                        &(o_exp_auto),
                        &(e),
                        &(hfd),
                        hlen,
                        PathOrigin::Explicit,
                        &mut (carry),
                        &mut (sink),
                        &mut (ctx),
                        &(paint),
                        sh,
                        SinkMode::Buffer
                    ))?,
                    None
                )) && ((sink).len() == 0usize))
                    && ((carry).len() == 0usize))
            );
            assert!(
                (((matches!(
                    (search_mapped_lines_inner(
                        hp,
                        &(o_exp_mm),
                        &(e),
                        &(hfd),
                        (MMAP_STREAM_MAX + 1usize),
                        PathOrigin::Explicit,
                        &mut (carry),
                        &mut (sink),
                        &mut (ctx),
                        &(paint),
                        sh,
                        SinkMode::Buffer
                    ))?,
                    None
                )) && ((sink).len() == 0usize))
                    && ((carry).len() == 0usize))
            );
            {
                let mut sw_max_len: usize = WALK_MMAP_MAX;
                let mut sw_over_len: usize = (WALK_MMAP_MAX + 1usize);
                let mut sm_max_len: usize = MMAP_STREAM_MAX;
                let mut sm_over_len: usize = (MMAP_STREAM_MAX + 1usize);
                let mut sp_line: &[u8] = b"top NEEDLE_MMAP_W4 line\n";
                assert!(((sp_line).len() == 24usize));
                let mut sw_max_path: String = std_path_join(&(root), "sparse_walk_max.bin");
                {
                    let mut wf: std_os_Fd =
                        (std_sys_Fs_open(&(sw_max_path), std_sys_OpenHow::Truncate))?;
                    defer!(std_os_close_quiet(wf.clone()));
                    (std_sys_Fs_write_all(wf.clone(), sp_line))?;
                    assert!(
                        (((wf).lseek(((sw_max_len - 1usize) as i64), sys::SEEK_SET))?
                            == (sw_max_len - 1usize))
                    );
                    (std_sys_Fs_write_all(wf.clone(), b"\n"))?;
                };
                let mut sw_over_path: String = std_path_join(&(root), "sparse_walk_over.bin");
                {
                    let mut wf: std_os_Fd =
                        (std_sys_Fs_open(&(sw_over_path), std_sys_OpenHow::Truncate))?;
                    defer!(std_os_close_quiet(wf.clone()));
                    (std_sys_Fs_write_all(wf.clone(), sp_line))?;
                    assert!(
                        (((wf).lseek(((sw_over_len - 1usize) as i64), sys::SEEK_SET))?
                            == (sw_over_len - 1usize))
                    );
                    (std_sys_Fs_write_all(wf.clone(), b"\n"))?;
                };
                let mut sm_max_path: String = std_path_join(&(root), "sparse_stream_max.bin");
                {
                    let mut wf: std_os_Fd =
                        (std_sys_Fs_open(&(sm_max_path), std_sys_OpenHow::Truncate))?;
                    defer!(std_os_close_quiet(wf.clone()));
                    (std_sys_Fs_write_all(wf.clone(), sp_line))?;
                    assert!(
                        (((wf).lseek(((sm_max_len - 1usize) as i64), sys::SEEK_SET))?
                            == (sm_max_len - 1usize))
                    );
                    (std_sys_Fs_write_all(wf.clone(), b"\n"))?;
                };
                let mut sm_over_path: String = std_path_join(&(root), "sparse_stream_over.bin");
                {
                    let mut wf: std_os_Fd =
                        (std_sys_Fs_open(&(sm_over_path), std_sys_OpenHow::Truncate))?;
                    defer!(std_os_close_quiet(wf.clone()));
                    (std_sys_Fs_write_all(wf.clone(), sp_line))?;
                    assert!(
                        (((wf).lseek(((sm_over_len - 1usize) as i64), sys::SEEK_SET))?
                            == (sm_over_len - 1usize))
                    );
                    (std_sys_Fs_write_all(wf.clone(), b"\n"))?;
                };
                let mut sw_max_fd: std_os_Fd =
                    (std_sys_Fs_open(&(sw_max_path), std_sys_OpenHow::Read))?;
                defer!(std_os_close_quiet(sw_max_fd.clone()));
                let mut sw_over_fd: std_os_Fd =
                    (std_sys_Fs_open(&(sw_over_path), std_sys_OpenHow::Read))?;
                defer!(std_os_close_quiet(sw_over_fd.clone()));
                let mut sm_max_fd: std_os_Fd =
                    (std_sys_Fs_open(&(sm_max_path), std_sys_OpenHow::Read))?;
                defer!(std_os_close_quiet(sm_max_fd.clone()));
                let mut sm_over_fd: std_os_Fd =
                    (std_sys_Fs_open(&(sm_over_path), std_sys_OpenHow::Read))?;
                defer!(std_os_close_quiet(sm_over_fd.clone()));
                assert!((std_sys_stat_size(((sw_max_fd).fstat())?) == (sw_max_len as i64)));
                assert!((((sw_max_fd).lseek(0i64, sys::SEEK_END))? == sw_max_len));
                assert!((((sw_max_fd).lseek(0i64, sys::SEEK_SET))? == 0usize));
                assert!((std_sys_stat_size(((sw_over_fd).fstat())?) == (sw_over_len as i64)));
                assert!((((sw_over_fd).lseek(0i64, sys::SEEK_END))? == sw_over_len));
                assert!((((sw_over_fd).lseek(0i64, sys::SEEK_SET))? == 0usize));
                assert!((std_sys_stat_size(((sm_max_fd).fstat())?) == (sm_max_len as i64)));
                assert!((((sm_max_fd).lseek(0i64, sys::SEEK_END))? == sm_max_len));
                assert!((((sm_max_fd).lseek(0i64, sys::SEEK_SET))? == 0usize));
                assert!((std_sys_stat_size(((sm_over_fd).fstat())?) == (sm_over_len as i64)));
                assert!((((sm_over_fd).lseek(0i64, sys::SEEK_END))? == sm_over_len));
                assert!((((sm_over_fd).lseek(0i64, sys::SEEK_SET))? == 0usize));
                {
                    let mut probe_w: std_ReadMap =
                        (std_os_mmap_ro_fd((sw_over_fd).borrow(), sw_over_len))?;
                    defer!({
                        let _ = std_ReadMap_close(probe_w.clone());
                        ();
                    });
                    assert!(((std_ReadMap_view_of(&probe_w)).len() == sw_over_len));
                };
                assert!((((sw_over_fd).lseek(0i64, sys::SEEK_CUR))? == 0usize));
                {
                    let mut probe_m: std_ReadMap =
                        (std_os_mmap_ro_fd((sm_over_fd).borrow(), sm_over_len))?;
                    defer!({
                        let _ = std_ReadMap_close(probe_m.clone());
                        ();
                    });
                    assert!(((std_ReadMap_view_of(&probe_m)).len() == sm_over_len));
                };
                assert!((((sm_over_fd).lseek(0i64, sys::SEEK_CUR))? == 0usize));
                let mut swm_v: Vec<u8> = (sw_max_path).as_bytes().to_vec();
                let mut swm_p: &[u8] = (swm_v).as_slice();
                let mut swo_v: Vec<u8> = (sw_over_path).as_bytes().to_vec();
                let mut swo_p: &[u8] = (swo_v).as_slice();
                let mut smm_v: Vec<u8> = (sm_max_path).as_bytes().to_vec();
                let mut smm_p: &[u8] = (smm_v).as_slice();
                let mut smo_v: Vec<u8> = (sm_over_path).as_bytes().to_vec();
                let mut smo_p: &[u8] = (smo_v).as_slice();
                let mut exp_swm_c: Bytes = Vec::<u8>::new();
                (exp_swm_c).extend_from_slice((sw_max_path).as_bytes());
                (exp_swm_c).extend_from_slice(b":1\n");
                let mut exp_swm_h: Bytes = Vec::<u8>::new();
                (exp_swm_h).extend_from_slice((sw_max_path).as_bytes());
                (exp_swm_h).extend_from_slice(b":1:top NEEDLE_MMAP_W4 line\n");
                let mut exp_swo_c: Bytes = Vec::<u8>::new();
                (exp_swo_c).extend_from_slice((sw_over_path).as_bytes());
                (exp_swo_c).extend_from_slice(b":1\n");
                let mut exp_smm_c: Bytes = Vec::<u8>::new();
                (exp_smm_c).extend_from_slice((sm_max_path).as_bytes());
                (exp_smm_c).extend_from_slice(b":1\n");
                let mut o_m1: Options = copy_options(&(base_o));
                o_m1.limit = Some(1usize);
                let mut o_h_m1: Options = copy_options(&(base_h));
                o_h_m1.limit = Some(1usize);
                let mut o_exp_m1: Options = copy_options(&(o_exp_mm));
                o_exp_m1.limit = Some(1usize);
                (carry).clear();
                (sink).clear();
                assert!((((sw_max_fd).lseek(0i64, sys::SEEK_SET))? == 0usize));
                let mut pos_swm_full: Option<FileHit> = (try_search_walked_mapped(
                    swm_p,
                    &(base_o),
                    &(e),
                    &(sw_max_fd),
                    sw_max_len,
                    &mut (carry),
                    &mut (sink),
                    &mut (ctx),
                    &(paint),
                    sh,
                    SinkMode::Buffer,
                ))?;
                if on_linux {
                    match pos_swm_full {
                        Some(hit) => {
                            assert!(
                                ((hit.matched && (hit.matched_lines == 1usize))
                                    && (hit.searched == sw_max_len))
                            )
                        }
                        None => {
                            assert!(false)
                        }
                    };
                    assert!(std_bytes_eq(
                        &((sink).as_slice()),
                        &((exp_swm_c).as_slice())
                    ));
                } else {
                    assert!(
                        (((matches!(pos_swm_full, None)) && ((sink).len() == 0usize))
                            && ((carry).len() == 0usize))
                    );
                };
                assert!((((sw_max_fd).lseek(0i64, sys::SEEK_CUR))? == 0usize));
                (carry).clear();
                (sink).clear();
                assert!((((sw_max_fd).lseek(0i64, sys::SEEK_SET))? == 0usize));
                let mut pos_swm_m1: Option<FileHit> = (try_search_walked_mapped(
                    swm_p,
                    &(o_m1),
                    &(e),
                    &(sw_max_fd),
                    sw_max_len,
                    &mut (carry),
                    &mut (sink),
                    &mut (ctx),
                    &(paint),
                    sh,
                    SinkMode::Buffer,
                ))?;
                if on_linux {
                    match pos_swm_m1 {
                        Some(hit) => {
                            assert!(
                                ((hit.matched && (hit.matched_lines == 1usize))
                                    && (hit.searched == sw_max_len))
                            )
                        }
                        None => {
                            assert!(false)
                        }
                    };
                    assert!(std_bytes_eq(
                        &((sink).as_slice()),
                        &((exp_swm_c).as_slice())
                    ));
                } else {
                    assert!(
                        (((matches!(pos_swm_m1, None)) && ((sink).len() == 0usize))
                            && ((carry).len() == 0usize))
                    );
                };
                assert!((((sw_max_fd).lseek(0i64, sys::SEEK_CUR))? == 0usize));
                (carry).clear();
                (sink).clear();
                assert!((((sw_max_fd).lseek(0i64, sys::SEEK_SET))? == 0usize));
                let mut pos_swm_h: Option<FileHit> = (try_search_walked_mapped(
                    swm_p,
                    &(o_h_m1),
                    &(e_h),
                    &(sw_max_fd),
                    sw_max_len,
                    &mut (carry),
                    &mut (sink),
                    &mut (ctx),
                    &(paint_h),
                    sh_h,
                    SinkMode::Buffer,
                ))?;
                if on_linux {
                    match pos_swm_h {
                        Some(hit) => {
                            assert!(
                                ((hit.matched && (hit.matched_lines == 1usize))
                                    && (hit.searched == (sp_line).len()))
                            )
                        }
                        None => {
                            assert!(false)
                        }
                    };
                    assert!(std_bytes_eq(
                        &((sink).as_slice()),
                        &((exp_swm_h).as_slice())
                    ));
                } else {
                    assert!(
                        (((matches!(pos_swm_h, None)) && ((sink).len() == 0usize))
                            && ((carry).len() == 0usize))
                    );
                };
                assert!((((sw_max_fd).lseek(0i64, sys::SEEK_CUR))? == 0usize));
                (carry).clear();
                (sink).clear();
                assert!((((sw_max_fd).lseek(0i64, sys::SEEK_SET))? == 0usize));
                let mut pos_swm_iw: Option<FileHit> = (search_mapped_lines_inner(
                    swm_p,
                    &(o_m1),
                    &(e),
                    &(sw_max_fd),
                    sw_max_len,
                    PathOrigin::Walked,
                    &mut (carry),
                    &mut (sink),
                    &mut (ctx),
                    &(paint),
                    sh,
                    SinkMode::Buffer,
                ))?;
                if on_linux {
                    match pos_swm_iw {
                        Some(hit) => {
                            assert!(
                                ((hit.matched && (hit.matched_lines == 1usize))
                                    && (hit.searched == sw_max_len))
                            )
                        }
                        None => {
                            assert!(false)
                        }
                    };
                    assert!(std_bytes_eq(
                        &((sink).as_slice()),
                        &((exp_swm_c).as_slice())
                    ));
                } else {
                    assert!(
                        (((matches!(pos_swm_iw, None)) && ((sink).len() == 0usize))
                            && ((carry).len() == 0usize))
                    );
                };
                assert!((((sw_max_fd).lseek(0i64, sys::SEEK_CUR))? == 0usize));
                (carry).clear();
                (sink).clear();
                assert!((((sw_over_fd).lseek(0i64, sys::SEEK_SET))? == 0usize));
                assert!(
                    ((((matches!(
                        (try_search_walked_mapped(
                            swo_p,
                            &(base_o),
                            &(e),
                            &(sw_over_fd),
                            sw_over_len,
                            &mut (carry),
                            &mut (sink),
                            &mut (ctx),
                            &(paint),
                            sh,
                            SinkMode::Buffer
                        ))?,
                        None
                    )) && ((sink).len() == 0usize))
                        && ((carry).len() == 0usize))
                        && (((sw_over_fd).lseek(0i64, sys::SEEK_CUR))? == 0usize))
                );
                assert!(
                    ((((matches!(
                        (try_search_walked_mapped(
                            swo_p,
                            &(o_m1),
                            &(e),
                            &(sw_over_fd),
                            sw_over_len,
                            &mut (carry),
                            &mut (sink),
                            &mut (ctx),
                            &(paint),
                            sh,
                            SinkMode::Buffer
                        ))?,
                        None
                    )) && ((sink).len() == 0usize))
                        && ((carry).len() == 0usize))
                        && (((sw_over_fd).lseek(0i64, sys::SEEK_CUR))? == 0usize))
                );
                assert!(
                    ((((matches!(
                        (try_search_walked_mapped(
                            swo_p,
                            &(base_h),
                            &(e_h),
                            &(sw_over_fd),
                            sw_over_len,
                            &mut (carry),
                            &mut (sink),
                            &mut (ctx),
                            &(paint_h),
                            sh_h,
                            SinkMode::Buffer
                        ))?,
                        None
                    )) && ((sink).len() == 0usize))
                        && ((carry).len() == 0usize))
                        && (((sw_over_fd).lseek(0i64, sys::SEEK_CUR))? == 0usize))
                );
                assert!(
                    ((((matches!(
                        (try_search_walked_mapped(
                            swo_p,
                            &(o_h_m1),
                            &(e_h),
                            &(sw_over_fd),
                            sw_over_len,
                            &mut (carry),
                            &mut (sink),
                            &mut (ctx),
                            &(paint_h),
                            sh_h,
                            SinkMode::Buffer
                        ))?,
                        None
                    )) && ((sink).len() == 0usize))
                        && ((carry).len() == 0usize))
                        && (((sw_over_fd).lseek(0i64, sys::SEEK_CUR))? == 0usize))
                );
                assert!(
                    ((((matches!(
                        (search_mapped_lines_inner(
                            swo_p,
                            &(base_o),
                            &(e),
                            &(sw_over_fd),
                            sw_over_len,
                            PathOrigin::Walked,
                            &mut (carry),
                            &mut (sink),
                            &mut (ctx),
                            &(paint),
                            sh,
                            SinkMode::Buffer
                        ))?,
                        None
                    )) && ((sink).len() == 0usize))
                        && ((carry).len() == 0usize))
                        && (((sw_over_fd).lseek(0i64, sys::SEEK_CUR))? == 0usize))
                );
                assert!(
                    ((((matches!(
                        (search_mapped_lines_inner(
                            swo_p,
                            &(o_m1),
                            &(e),
                            &(sw_over_fd),
                            sw_over_len,
                            PathOrigin::Walked,
                            &mut (carry),
                            &mut (sink),
                            &mut (ctx),
                            &(paint),
                            sh,
                            SinkMode::Buffer
                        ))?,
                        None
                    )) && ((sink).len() == 0usize))
                        && ((carry).len() == 0usize))
                        && (((sw_over_fd).lseek(0i64, sys::SEEK_CUR))? == 0usize))
                );
                let mut pos_swo_exp: Option<FileHit> = (search_mapped_lines_inner(
                    swo_p,
                    &(o_exp_m1),
                    &(e),
                    &(sw_over_fd),
                    sw_over_len,
                    PathOrigin::Explicit,
                    &mut (carry),
                    &mut (sink),
                    &mut (ctx),
                    &(paint),
                    sh,
                    SinkMode::Buffer,
                ))?;
                match pos_swo_exp {
                    Some(hit) => {
                        assert!(
                            ((hit.matched && (hit.matched_lines == 1usize))
                                && (hit.searched == sw_over_len))
                        )
                    }
                    None => {
                        assert!(false)
                    }
                };
                assert!(
                    (std_bytes_eq(&((sink).as_slice()), &((exp_swo_c).as_slice()))
                        && (((sw_over_fd).lseek(0i64, sys::SEEK_CUR))? == 0usize))
                );
                (carry).clear();
                (sink).clear();
                assert!((((sm_max_fd).lseek(0i64, sys::SEEK_SET))? == 0usize));
                let mut pos_smm_ie: Option<FileHit> = (search_mapped_lines_inner(
                    smm_p,
                    &(o_exp_m1),
                    &(e),
                    &(sm_max_fd),
                    sm_max_len,
                    PathOrigin::Explicit,
                    &mut (carry),
                    &mut (sink),
                    &mut (ctx),
                    &(paint),
                    sh,
                    SinkMode::Buffer,
                ))?;
                match pos_smm_ie {
                    Some(hit) => {
                        assert!(
                            ((hit.matched && (hit.matched_lines == 1usize))
                                && (hit.searched == sm_max_len))
                        )
                    }
                    None => {
                        assert!(false)
                    }
                };
                assert!(
                    (std_bytes_eq(&((sink).as_slice()), &((exp_smm_c).as_slice()))
                        && (((sm_max_fd).lseek(0i64, sys::SEEK_CUR))? == 0usize))
                );
                (carry).clear();
                (sink).clear();
                assert!((((sm_max_fd).lseek(0i64, sys::SEEK_SET))? == 0usize));
                let mut pos_smm_he: Option<FileHit> = (try_search_huge_mapped_lines(
                    smm_p,
                    &(o_exp_m1),
                    &(e),
                    &(sm_max_fd),
                    sm_max_len,
                    PathOrigin::Explicit,
                    &mut (carry),
                    &mut (sink),
                    &mut (ctx),
                    &(paint),
                    sh,
                    SinkMode::Buffer,
                ))?;
                match pos_smm_he {
                    Some(hit) => {
                        assert!(
                            ((hit.matched && (hit.matched_lines == 1usize))
                                && (hit.searched == sm_max_len))
                        )
                    }
                    None => {
                        assert!(false)
                    }
                };
                assert!(
                    (std_bytes_eq(&((sink).as_slice()), &((exp_smm_c).as_slice()))
                        && (((sm_max_fd).lseek(0i64, sys::SEEK_CUR))? == 0usize))
                );
                (carry).clear();
                (sink).clear();
                assert!((((sm_over_fd).lseek(0i64, sys::SEEK_SET))? == 0usize));
                assert!(
                    ((((matches!(
                        (try_search_walked_mapped(
                            smo_p,
                            &(base_o),
                            &(e),
                            &(sm_over_fd),
                            sm_over_len,
                            &mut (carry),
                            &mut (sink),
                            &mut (ctx),
                            &(paint),
                            sh,
                            SinkMode::Buffer
                        ))?,
                        None
                    )) && ((sink).len() == 0usize))
                        && ((carry).len() == 0usize))
                        && (((sm_over_fd).lseek(0i64, sys::SEEK_CUR))? == 0usize))
                );
                assert!(
                    ((((matches!(
                        (search_mapped_lines_inner(
                            smo_p,
                            &(base_o),
                            &(e),
                            &(sm_over_fd),
                            sm_over_len,
                            PathOrigin::Walked,
                            &mut (carry),
                            &mut (sink),
                            &mut (ctx),
                            &(paint),
                            sh,
                            SinkMode::Buffer
                        ))?,
                        None
                    )) && ((sink).len() == 0usize))
                        && ((carry).len() == 0usize))
                        && (((sm_over_fd).lseek(0i64, sys::SEEK_CUR))? == 0usize))
                );
                assert!(
                    ((((matches!(
                        (search_mapped_lines_inner(
                            smo_p,
                            &(o_m1),
                            &(e),
                            &(sm_over_fd),
                            sm_over_len,
                            PathOrigin::Walked,
                            &mut (carry),
                            &mut (sink),
                            &mut (ctx),
                            &(paint),
                            sh,
                            SinkMode::Buffer
                        ))?,
                        None
                    )) && ((sink).len() == 0usize))
                        && ((carry).len() == 0usize))
                        && (((sm_over_fd).lseek(0i64, sys::SEEK_CUR))? == 0usize))
                );
                assert!(
                    ((((matches!(
                        (search_mapped_lines_inner(
                            smo_p,
                            &(o_exp_mm),
                            &(e),
                            &(sm_over_fd),
                            sm_over_len,
                            PathOrigin::Explicit,
                            &mut (carry),
                            &mut (sink),
                            &mut (ctx),
                            &(paint),
                            sh,
                            SinkMode::Buffer
                        ))?,
                        None
                    )) && ((sink).len() == 0usize))
                        && ((carry).len() == 0usize))
                        && (((sm_over_fd).lseek(0i64, sys::SEEK_CUR))? == 0usize))
                );
                assert!(
                    ((((matches!(
                        (search_mapped_lines_inner(
                            smo_p,
                            &(o_exp_m1),
                            &(e),
                            &(sm_over_fd),
                            sm_over_len,
                            PathOrigin::Explicit,
                            &mut (carry),
                            &mut (sink),
                            &mut (ctx),
                            &(paint),
                            sh,
                            SinkMode::Buffer
                        ))?,
                        None
                    )) && ((sink).len() == 0usize))
                        && ((carry).len() == 0usize))
                        && (((sm_over_fd).lseek(0i64, sys::SEEK_CUR))? == 0usize))
                );
                assert!(
                    ((((matches!(
                        (try_search_huge_mapped_lines(
                            smo_p,
                            &(o_exp_mm),
                            &(e),
                            &(sm_over_fd),
                            sm_over_len,
                            PathOrigin::Explicit,
                            &mut (carry),
                            &mut (sink),
                            &mut (ctx),
                            &(paint),
                            sh,
                            SinkMode::Buffer
                        ))?,
                        None
                    )) && ((sink).len() == 0usize))
                        && ((carry).len() == 0usize))
                        && (((sm_over_fd).lseek(0i64, sys::SEEK_CUR))? == 0usize))
                );
                assert!(
                    ((((matches!(
                        (try_search_huge_mapped_lines(
                            smo_p,
                            &(o_exp_m1),
                            &(e),
                            &(sm_over_fd),
                            sm_over_len,
                            PathOrigin::Explicit,
                            &mut (carry),
                            &mut (sink),
                            &mut (ctx),
                            &(paint),
                            sh,
                            SinkMode::Buffer
                        ))?,
                        None
                    )) && ((sink).len() == 0usize))
                        && ((carry).len() == 0usize))
                        && (((sm_over_fd).lseek(0i64, sys::SEEK_CUR))? == 0usize))
                );
                (carry).clear();
                (sink).clear();
            };
            let mut dfd: std_os_Fd = (std_sys_Fs_open(&(wdir), std_sys_OpenHow::Read))?;
            defer!(std_os_close_quiet(dfd.clone()));
            let mut rp_v: Vec<u8> = (wdir).as_bytes().to_vec();
            assert!(
                (((matches!(
                    (try_search_walked_mapped(
                        &((rp_v).as_slice()),
                        &(base_o),
                        &(e),
                        &(dfd),
                        hlen,
                        &mut (carry),
                        &mut (sink),
                        &mut (ctx),
                        &(paint),
                        sh,
                        SinkMode::Buffer
                    ))?,
                    None
                )) && ((sink).len() == 0usize))
                    && ((carry).len() == 0usize))
            );
            assert!(
                (((matches!(
                    (search_mapped_lines_inner(
                        &((rp_v).as_slice()),
                        &(base_o),
                        &(e),
                        &(dfd),
                        HUGE,
                        PathOrigin::Walked,
                        &mut (carry),
                        &mut (sink),
                        &mut (ctx),
                        &(paint),
                        sh,
                        SinkMode::Buffer
                    ))?,
                    None
                )) && ((sink).len() == 0usize))
                    && ((carry).len() == 0usize))
            );
            let mut exp_wc: Bytes = Vec::<u8>::new();
            (exp_wc).extend_from_slice((hpath).as_bytes());
            (exp_wc).extend_from_slice(b":3\n");
            (exp_wc).extend_from_slice((spath).as_bytes());
            (exp_wc).extend_from_slice(b":1\n");
            let mut oc_on: Options = (argv_opts(
                &([
                    "-H".to_owned(),
                    "--no-ignore".to_owned(),
                    "--sort".to_owned(),
                    "path".to_owned(),
                    "-a".to_owned(),
                    "-c".to_owned(),
                    "-F".to_owned(),
                    "NEEDLE_MMAP_W4".to_owned(),
                ]),
            ))?;
            oc_on.walk_mmap = true;
            let mut oc_off: Options = (argv_opts(
                &([
                    "-H".to_owned(),
                    "--no-ignore".to_owned(),
                    "--sort".to_owned(),
                    "path".to_owned(),
                    "-a".to_owned(),
                    "-c".to_owned(),
                    "-F".to_owned(),
                    "NEEDLE_MMAP_W4".to_owned(),
                ]),
            ))?;
            oc_off.walk_mmap = false;
            let mut tc1: Totals = Totals {
                searches: 0,
                matched_files: 0,
                bytes: 0,
                lines: 0,
                matches: 0,
                bytes_printed: 0,
                elapsed_ns: 0,
            };
            let mut sc1: Bytes = Vec::<u8>::new();
            let mut cc1: Ctx = Ctx_new(0usize, 0usize);
            let mut tc2: Totals = Totals {
                searches: 0,
                matched_files: 0,
                bytes: 0,
                lines: 0,
                matches: 0,
                bytes_printed: 0,
                elapsed_ns: 0,
            };
            let mut sc2: Bytes = Vec::<u8>::new();
            let mut cc2: Ctx = Ctx_new(0usize, 0usize);
            let mut rc1: ParDirOutcome = (par_search_dir(
                (wdir).as_bytes(),
                RootPrefix::Keep,
                &(None),
                &([]),
                &(oc_on),
                &((Engine_new(&(oc_on)))?),
                false,
                1usize,
                SinkMode::Buffer,
                &mut (tc1),
                &mut (sc1),
                &mut (cc1),
            ))?;
            let mut rc2: ParDirOutcome = (par_search_dir(
                (wdir).as_bytes(),
                RootPrefix::Keep,
                &(None),
                &([]),
                &(oc_off),
                &((Engine_new(&(oc_off)))?),
                false,
                1usize,
                SinkMode::Buffer,
                &mut (tc2),
                &mut (sc2),
                &mut (cc2),
            ))?;
            assert!((((rc1.matched && rc2.matched) && !(rc1.had_error)) && !(rc2.had_error)));
            assert!(
                (((totals_eq(tc1, tc2) && (tc1.searches == 2usize))
                    && (tc1.matched_files == 2usize))
                    && (tc1.lines == 4usize))
            );
            assert!(
                (std_bytes_eq(&((sc1).as_slice()), &((sc2).as_slice()))
                    && std_bytes_eq(&((sc1).as_slice()), &((exp_wc).as_slice())))
            );
            let mut exp_wn: Bytes = Vec::<u8>::new();
            (exp_wn).extend_from_slice((hpath).as_bytes());
            (exp_wn).extend_from_slice(b":1:top NEEDLE_MMAP_W4 line\n");
            (exp_wn).extend_from_slice((hpath).as_bytes());
            (exp_wn).extend_from_slice(b":16386:mid\x00NEEDLE_MMAP_W4 after nul\n");
            (exp_wn).extend_from_slice((hpath).as_bytes());
            (exp_wn).extend_from_slice(b":32772:tail NEEDLE_MMAP_W4 no nl\n");
            (exp_wn).extend_from_slice((spath).as_bytes());
            (exp_wn).extend_from_slice(b":1:companion NEEDLE_MMAP_W4 line\n");
            let mut on_on: Options = (argv_opts(
                &([
                    "-H".to_owned(),
                    "--no-ignore".to_owned(),
                    "--sort".to_owned(),
                    "path".to_owned(),
                    "-a".to_owned(),
                    "-n".to_owned(),
                    "-F".to_owned(),
                    "NEEDLE_MMAP_W4".to_owned(),
                ]),
            ))?;
            on_on.walk_mmap = true;
            let mut on_off: Options = (argv_opts(
                &([
                    "-H".to_owned(),
                    "--no-ignore".to_owned(),
                    "--sort".to_owned(),
                    "path".to_owned(),
                    "-a".to_owned(),
                    "-n".to_owned(),
                    "-F".to_owned(),
                    "NEEDLE_MMAP_W4".to_owned(),
                ]),
            ))?;
            on_off.walk_mmap = false;
            let mut tn1: Totals = Totals {
                searches: 0,
                matched_files: 0,
                bytes: 0,
                lines: 0,
                matches: 0,
                bytes_printed: 0,
                elapsed_ns: 0,
            };
            let mut sn1: Bytes = Vec::<u8>::new();
            let mut cn1: Ctx = Ctx_new(0usize, 0usize);
            let mut tn2: Totals = Totals {
                searches: 0,
                matched_files: 0,
                bytes: 0,
                lines: 0,
                matches: 0,
                bytes_printed: 0,
                elapsed_ns: 0,
            };
            let mut sn2: Bytes = Vec::<u8>::new();
            let mut cn2: Ctx = Ctx_new(0usize, 0usize);
            let mut rn1: ParDirOutcome = (par_search_dir(
                (wdir).as_bytes(),
                RootPrefix::Keep,
                &(None),
                &([]),
                &(on_on),
                &((Engine_new(&(on_on)))?),
                false,
                1usize,
                SinkMode::Buffer,
                &mut (tn1),
                &mut (sn1),
                &mut (cn1),
            ))?;
            let mut rn2: ParDirOutcome = (par_search_dir(
                (wdir).as_bytes(),
                RootPrefix::Keep,
                &(None),
                &([]),
                &(on_off),
                &((Engine_new(&(on_off)))?),
                false,
                1usize,
                SinkMode::Buffer,
                &mut (tn2),
                &mut (sn2),
                &mut (cn2),
            ))?;
            assert!((((rn1.matched && rn2.matched) && !(rn1.had_error)) && !(rn2.had_error)));
            assert!(
                (((totals_eq(tn1, tn2) && (tn1.searches == 2usize))
                    && (tn1.matched_files == 2usize))
                    && (tn1.lines == 4usize))
            );
            assert!(
                (std_bytes_eq(&((sn1).as_slice()), &((sn2).as_slice()))
                    && std_bytes_eq(&((sn1).as_slice()), &((exp_wn).as_slice())))
            );
        }
    };
    Ok(())
}

// apps/bgrep/parallel_tests.blood:3017
pub fn make_files_reopen_batch(
    mut entries: &[String],
    mut kinds: &[std_sys_FileKind],
) -> (Bytes, Vec<walk_RawDirItem>) {
    assert!(((entries).len() == (kinds).len()));
    let mut names: Bytes = Vec::<u8>::new();
    let mut spans: Vec<walk_RawDirItem> = vec![];
    let mut i: usize = 0;
    while (i < (entries).len()) {
        let mut name: String = (entries)[i].clone();
        let mut nb: &[u8] = (name).as_bytes();
        let mut off: u32 = ((names).len() as u32);
        (names).extend_from_slice(nb);
        (names).push(0u8);
        (spans).push(walk_RawDirItem {
            off: off,
            len: (nb.len() as u32),
            kind: (kinds)[i],
            hidden: false,
            ino: 0usize,
            meta: BulkMeta {
                present: false,
                size: 0,
                disk: 0,
                mtime_ns: 0,
                mode: 0,
            },
        });
        i += 1;
    }
    (names.clone(), spans.clone())
}

// apps/bgrep/parallel_tests.blood:3034
pub fn run_sorted_files_once(
    mut root: &str,
    mut sub_rel: &str,
    mut entries: &[String],
    mut kinds: &[std_sys_FileKind],
    mut args: &[String],
) -> Result<(bool, bool, usize, String), Many> {
    Ok({
        let mut opts: Options = (argv_opts(&(args)))?;
        let mut engine: Engine = (Engine_new(&(opts)))?;
        let mut root_b: &[u8] = (root).as_bytes();
        let mut root_cstr: Bytes = make_cstr_bytes(root_b);
        let mut root_dir: std_os_DirFd = (open_dir_cstr(&(root_cstr), true))?;
        defer!(std_os_DirFd_close_quiet(root_dir.clone()));
        let mut sub_b: &[u8] = (sub_rel).as_bytes();
        let mut sub_path: String = t_host_join(root, sub_rel);
        let mut sub_cstr: Bytes = make_cstr_bytes((sub_path).as_bytes());
        let mut rel_off: u32 = ((root_b.len()
            + (if needs_path_sep_in(std_path_host_flavor(), root_b) {
                1usize
            } else {
                0usize
            })) as u32);
        let (names, spans) = make_files_reopen_batch(&(entries), &(kinds));
        let mut slot: DirSlot = new_dir_slot(0u32, 0u32, 0usize, ROOT_DFS_HI);
        slot.listed = true;
        slot.plan = vec![PlanStep::Files { batch_idx: 0u32 }];
        slot.batches = vec![None];
        slot.batch_done = vec![false];
        let mut init_st: WalkState = WalkState {
            dirs: vec![slot.clone()],
            dig_bank: walk_DigBank_new(),
            work_heap: vec![],
            frontier: vec![FrontierFrame {
                dir_id: 0u32,
                step_idx: 0u32,
            }],
            coalesce_out: Vec::<u8>::new(),
            spare_out: Vec::<u8>::new(),
            free_bufs: vec![],
            coalesce_err: vec![],
            in_flight_reserved: 64usize,
            pending_units: 1usize,
            buffered_bytes: 0,
            active_flush_bytes: 0,
            peak_buffered_bytes: 0,
            parked_waiters: 0,
            flushing: false,
            printed_any: false,
            totals: Totals {
                searches: 0,
                matched_files: 0,
                bytes: 0,
                lines: 0,
                matches: 0,
                bytes_printed: 0,
                elapsed_ns: 0,
            },
            matched: false,
            had_error: false,
            epipe: false,
            write_errno: 0,
            flushes_done: 0,
            heap_scan_queue: vec![],
        };
        let mut cfg: WalkRunCfg = WalkRunCfg {
            color: false,
            sink_mode: SinkMode::Buffer,
            caps: ReorderCaps {
                soft_cap: 65536usize,
                hard_cap: 131072usize,
                flush_bytes: 65536usize,
            },
            sub_batch_cap: 65536usize,
            unit_reserve: 64usize,
            max_free_bufs: 1usize,
        };
        let mut run: SortedRun = SortedRun {
            shown_prefix: make_shown_prefix_bytes(root_b, RootPrefix::Keep),
            glob_prefix: Vec::<u8>::new(),
            opts: opts.clone(),
            engine: engine.clone(),
        };
        let mut pool: SortedPool = SortedPool {
            mutex: std_sync_Mutex_new(init_st.clone()),
            wake: std_sync_Channel_unbounded(),
            captured: std_sync_Mutex_new(Vec::<u8>::new()),
            cfg: cfg,
        };
        let mut worker: SortedWorker = SortedWorker {
            list: SortedListBufs {
                dent: Vec::<u8>::new(),
                names: Vec::<u8>::new(),
                spans: vec![],
            },
            scratch: Vec::<u8>::new(),
            ctx: Ctx_new(0usize, 0usize),
            log: FragmentLog {
                rows: Vec::<u8>::new(),
                dir_rows: Vec::<u8>::new(),
                dirty: false,
            },
        };
        let mut ft: FileTask = FileTask {
            dir_id: 0u32,
            dfs_key: 0usize,
            step_idx: 0u32,
            batch_idx: 0u32,
            at: 0u32,
            names: names.clone(),
            spans: spans.clone(),
            reserved: 64usize,
            deferred_huge: false,
        };
        let mut dref: SortedDirRef = SortedDirRef {
            rel: path_bytes(sub_b),
            cstr: sub_cstr.clone(),
            off: rel_off,
        };
        std::thread::scope(|scope| {
            let mut tok: std_tasks_CancelToken = std_tasks_scope_token();
            process_sorted_files(
                ft.clone(),
                Vec::<u8>::new(),
                &(dref),
                &(root_dir),
                &(run),
                &(pool),
                &(tok),
                &mut (worker),
            );
        });
        let SortedPool {
            mutex: wm,
            wake: wc,
            captured: cap,
            cfg: _c,
        } = pool.clone();
        (wc).close();
        let _ = std_sync_Channel_into_vec(wc.clone());
        let mut cap_bytes: Bytes = std_sync_Mutex_into_inner(cap.clone());
        let mut final_st: WalkState = std_sync_Mutex_into_inner(wm.clone());
        drain_frontier_into_coalesce(&mut (final_st), &(opts), usize::MAX, cfg.max_free_bufs);
        for msg in (final_st.coalesce_err).iter().cloned() {
            std_sys_Stdio_eprintln(msg.to_owned());
        }
        (cap_bytes).extend_from_slice(&((final_st.coalesce_out).as_slice()));
        let mut out_s: String = String::from_utf8_lossy(&((cap_bytes).as_slice())).into_owned();
        (
            final_st.matched,
            final_st.had_error,
            (final_st.in_flight_reserved + final_st.pending_units),
            out_s.to_owned(),
        )
    })
}

// apps/bgrep/parallel_tests.blood:3112
/// process_sorted_files in --files --max-filesize mode reports dir reopen failure instead of emitting unfiltered paths
#[test]
fn test_parallel_tests_3112() -> Result<(), TestError> {
    if (std_os_target_os() == 3u8) {
        return Ok(());
    };
    {
        let _layers = layer(
            "std.sys.SystemFs,std.os.Libc,std.tasks.Tasks.Deterministic,std.sys.Stdio.Capture",
        );
        {
            let mut root: String =
                (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_c194".to_owned()))?;
            defer!(t_cleanup(&(root)));
            let mut sub: String = t_host_join(&(root), "sub");
            (std_sys_Fs_make_dir_all(&(sub)))?;
            (std_sys_Fs_write(&(t_host_join(&(sub), "small.txt")), &(text("ok"))))?;
            (std_sys_Fs_write(
                &(t_host_join(&(sub), "big.txt")),
                &(text("0123456789abcdef")),
            ))?;
            std_sys_Stdio_Capture_clear_stderr();
            let (ok_m, ok_e, ok_rem, ok_out) = (run_sorted_files_once(
                &(root),
                "sub",
                &(["big.txt".to_owned(), "small.txt".to_owned()]),
                &([std_sys_FileKind::File, std_sys_FileKind::File]),
                &([
                    "--files".to_owned(),
                    "--max-filesize".to_owned(),
                    "8".to_owned(),
                    "--sort=path".to_owned(),
                ]),
            ))?;
            assert!(
                (((ok_m && !(ok_e)) && (ok_rem == 0usize))
                    && ((std_sys_Stdio_Capture_stderr_text())? == ""))
            );
            assert!(((ok_out).contains("small.txt") && !((ok_out).contains("big.txt"))));
            std_sys_Stdio_Capture_clear_stderr();
            let (miss_m, miss_e, miss_rem, miss_out) = (run_sorted_files_once(
                &(root),
                "gone",
                &(["big.txt".to_owned()]),
                &([std_sys_FileKind::File]),
                &([
                    "--files".to_owned(),
                    "--max-filesize".to_owned(),
                    "8".to_owned(),
                    "--sort=path".to_owned(),
                ]),
            ))?;
            let mut miss_err: String = (std_sys_Stdio_Capture_stderr_text())?;
            assert!((((!(miss_m) && miss_e) && (miss_rem == 0usize)) && (miss_out == "")));
            assert!(((miss_err).contains("big.txt") && (miss_err).contains("bgrep: ")));
            std_sys_Stdio_Capture_clear_stderr();
            let (nm_m, nm_e, nm_rem, nm_out) = (run_sorted_files_once(
                &(root),
                "gone",
                &(["big.txt".to_owned()]),
                &([std_sys_FileKind::File]),
                &([
                    "--files".to_owned(),
                    "--max-filesize".to_owned(),
                    "8".to_owned(),
                    "--sort=path".to_owned(),
                    "--no-messages".to_owned(),
                ]),
            ))?;
            assert!(
                ((((!(nm_m) && nm_e) && (nm_rem == 0usize)) && (nm_out == ""))
                    && ((std_sys_Stdio_Capture_stderr_text())? == ""))
            );
            if (((std_os_current_euid()).unwrap_or_else(|| 0u32)) != 0u32) {
                let mut sfd: std_os_Fd = (std_os_open(sub.to_owned(), sys::O_RDONLY, 0u32))?;
                defer!({
                    let _ = std_os_fchmod(((sfd).borrow()).raw_fd(), 493u32);
                    std_os_close_quiet(sfd.clone());
                });
                (std_os_fchmod(((sfd).borrow()).raw_fd(), 0u32))?;
                std_sys_Stdio_Capture_clear_stderr();
                let (acc_m, acc_e, acc_rem, acc_out) = (run_sorted_files_once(
                    &(root),
                    "sub",
                    &(["big.txt".to_owned()]),
                    &([std_sys_FileKind::File]),
                    &([
                        "--files".to_owned(),
                        "--max-filesize".to_owned(),
                        "8".to_owned(),
                        "--sort=path".to_owned(),
                    ]),
                ))?;
                let mut acc_err: String = (std_sys_Stdio_Capture_stderr_text())?;
                assert!((((!(acc_m) && acc_e) && (acc_rem == 0usize)) && (acc_out == "")));
                assert!(((acc_err).contains("big.txt") && (acc_err).contains("bgrep: ")));
            };
        }
    };
    Ok(())
}

// apps/bgrep/parallel_tests.blood:3158
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct PruneItemId {
    pub is_dir: bool,
    pub dir_id: u32,
    pub step_idx: u32,
    pub batch_idx: u32,
    pub dfs_key: usize,
    pub deferred_huge: bool,
}

// apps/bgrep/parallel_tests.blood:3167
pub fn prune_item_id(mut item: &WorkItem) -> PruneItemId {
    match (*item).clone() {
        WorkItem::Dir { value: dt } => PruneItemId {
            is_dir: true,
            dir_id: dt.dir_id,
            step_idx: 0u32,
            batch_idx: 0u32,
            dfs_key: dt.dfs_key,
            deferred_huge: false,
        },
        WorkItem::Files { value: ft } => PruneItemId {
            is_dir: false,
            dir_id: ft.dir_id,
            step_idx: ft.step_idx,
            batch_idx: ft.batch_idx,
            dfs_key: ft.dfs_key,
            deferred_huge: ft.deferred_huge,
        },
    }
}

// apps/bgrep/parallel_tests.blood:3174
pub fn prune_item_eq(mut a: PruneItemId, mut b: PruneItemId) -> bool {
    ((((((a.is_dir == b.is_dir) && (a.dir_id == b.dir_id)) && (a.step_idx == b.step_idx))
        && (a.batch_idx == b.batch_idx))
        && (a.dfs_key == b.dfs_key))
        && (a.deferred_huge == b.deferred_huge))
}

// apps/bgrep/parallel_tests.blood:3179
pub fn make_prune_cfg(
    mut soft_cap: usize,
    mut hard_cap: usize,
    mut unit_reserve: usize,
) -> WalkRunCfg {
    WalkRunCfg {
        color: false,
        sink_mode: SinkMode::Buffer,
        caps: ReorderCaps {
            soft_cap: soft_cap,
            hard_cap: hard_cap,
            flush_bytes: 16usize,
        },
        sub_batch_cap: 16usize,
        unit_reserve: unit_reserve,
        max_free_bufs: 4usize,
    }
}

// apps/bgrep/parallel_tests.blood:3190
pub fn make_prune_state(mut root_hi: usize) -> WalkState {
    WalkState {
        dirs: vec![new_dir_slot(0u32, 0u32, 0usize, root_hi)],
        dig_bank: walk_DigBank_new(),
        work_heap: vec![],
        frontier: vec![FrontierFrame {
            dir_id: 0u32,
            step_idx: 0u32,
        }],
        coalesce_out: Vec::<u8>::new(),
        spare_out: Vec::<u8>::new(),
        free_bufs: vec![],
        coalesce_err: vec![],
        buffered_bytes: 0,
        in_flight_reserved: 0,
        active_flush_bytes: 0,
        peak_buffered_bytes: 0,
        pending_units: 0,
        parked_waiters: 0,
        flushing: false,
        printed_any: false,
        totals: Totals {
            searches: 0,
            matched_files: 0,
            bytes: 0,
            lines: 0,
            matches: 0,
            bytes_printed: 0,
            elapsed_ns: 0,
        },
        matched: false,
        had_error: false,
        epipe: false,
        write_errno: 0,
        flushes_done: 0,
        heap_scan_queue: vec![],
    }
}

// apps/bgrep/parallel_tests.blood:3203
pub fn make_prune_child_dir(mut order_pos: u32) -> PendingChildDir {
    PendingChildDir {
        rel: Vec::<u8>::new(),
        path_cstr: Vec::<u8>::new(),
        rel_off: 0u32,
        order_pos: order_pos,
    }
}

// apps/bgrep/parallel_tests.blood:3207
pub fn make_prune_file_batch(mut order_pos: u32) -> FileBatch {
    FileBatch {
        names: Vec::<u8>::new(),
        spans: vec![],
        order_pos: order_pos,
    }
}

// apps/bgrep/parallel_tests.blood:3211
pub fn make_prune_dir_task(mut dir_id: u32, mut dfs_key: usize) -> WorkItem {
    WorkItem::Dir {
        value: DirTask {
            dir_id: dir_id,
            dfs_key: dfs_key,
            rel: Vec::<u8>::new(),
            path_cstr: Vec::<u8>::new(),
            rel_off: 0u32,
            dig_id: 0usize,
            inline_ok: false,
            depth: 0,
            ancestors: vec![],
        },
    }
}

// apps/bgrep/parallel_tests.blood:3218
pub fn make_prune_file_task(
    mut dir_id: u32,
    mut dfs_key: usize,
    mut step_idx: u32,
    mut batch_idx: u32,
    mut deferred_huge: bool,
) -> WorkItem {
    WorkItem::Files {
        value: FileTask {
            dir_id: dir_id,
            dfs_key: dfs_key,
            step_idx: step_idx,
            batch_idx: batch_idx,
            at: 0u32,
            names: Vec::<u8>::new(),
            spans: vec![],
            reserved: 0usize,
            deferred_huge: deferred_huge,
        },
    }
}

// apps/bgrep/parallel_tests.blood:3225
pub fn publish_prune_dir(
    mut st: &mut WalkState,
    mut dir_id: u32,
    mut depth: u32,
    mut subdirs: Vec<PendingChildDir>,
    mut batches: Vec<FileBatch>,
    mut total_steps: u32,
    mut consume_self: bool,
    mut opts: &Options,
) -> () {
    publish_dir_plan(
        &mut (*st),
        dir_id,
        depth,
        Vec::<u8>::new(),
        Vec::<u8>::new(),
        0u32,
        walk_DirIgnore_root(false),
        vec![],
        vec![],
        subdirs.clone(),
        batches.clone(),
        total_steps,
        None,
        consume_self,
        &(*opts),
        4usize,
    );
}

// apps/bgrep/parallel_tests.blood:3237
pub fn assert_prune_min_heap(mut st: &WalkState) -> () {
    let mut n: usize = ((*st).work_heap).len();
    if (n <= 1usize) {
        return ();
    };
    for i in 1usize..n {
        let mut p: usize = ((i - 1usize) / 2usize);
        let mut ki: usize = match ((*st).work_heap)[i].clone() {
            WorkItem::Dir { value: d } => d.dfs_key,
            WorkItem::Files { value: f } => f.dfs_key,
        };
        let mut kp: usize = match ((*st).work_heap)[p].clone() {
            WorkItem::Dir { value: d } => d.dfs_key,
            WorkItem::Files { value: f } => f.dfs_key,
        };
        assert!((kp <= ki));
    }
}

// apps/bgrep/parallel_tests.blood:3248
pub fn oracle_is_exact(mut st: &WalkState, mut item: &WorkItem) -> bool {
    if (((*st).frontier).len() == 0usize) {
        return false;
    };
    let mut f: FrontierFrame = ((*st).frontier)[(((*st).frontier).len() - 1usize)];
    let mut fd: usize = (f.dir_id as usize);
    if (fd >= ((*st).dirs).len()) {
        return false;
    };
    match (*item).clone() {
        WorkItem::Dir { value: dt } => {
            if !((((*st).dirs)[fd]).listed) {
                (dt.dir_id == f.dir_id)
            } else {
                let mut step: usize = (f.step_idx as usize);
                ((step < ((((*st).dirs)[fd]).plan).len())
                    && (if let PlanStep::SubDir {
                        child_dir_id: child_dir_id,
                    } = (((((*st).dirs)[fd]).plan)[step])
                        && (child_dir_id == dt.dir_id)
                    {
                        true
                    } else {
                        false
                    }))
            }
        }
        WorkItem::Files { value: ft } => {
            (((((*st).dirs)[fd]).listed && (ft.dir_id == f.dir_id)) && (ft.step_idx == f.step_idx))
        }
    }
}

// apps/bgrep/parallel_tests.blood:3265
pub fn oracle_is_under(mut st: &WalkState, mut item: &WorkItem) -> bool {
    if (((*st).frontier).len() == 0usize) {
        return false;
    };
    let mut f: FrontierFrame = ((*st).frontier)[(((*st).frontier).len() - 1usize)];
    let mut cur: u32 = match (*item).clone() {
        WorkItem::Dir { value: dt } => dt.dir_id,
        WorkItem::Files { value: ft } => ft.dir_id,
    };
    if (cur == f.dir_id) {
        return match (*item).clone() {
            WorkItem::Dir { value: _ } => true,
            WorkItem::Files { value: ft } => (ft.step_idx >= f.step_idx),
        };
    };
    let mut guard: usize = (((*st).dirs).len() + 1usize);
    while (cur != 0u32) && (guard > 0usize) {
        guard -= 1usize;
        let mut idx: usize = (cur as usize);
        if (idx >= ((*st).dirs).len()) {
            return false;
        };
        let mut p: u32 = (((*st).dirs)[idx]).parent_dir_id;
        if (p == f.dir_id) {
            return ((((*st).dirs)[idx]).parent_step_idx >= f.step_idx);
        };
        cur = p;
    }
    false
}

// apps/bgrep/parallel_tests.blood:3284
pub fn oracle_is_deferred(
    mut st: &WalkState,
    mut item: &WorkItem,
    mut live: usize,
    mut soft_cap: usize,
) -> bool {
    match (*item).clone() {
        WorkItem::Files { value: ft } => {
            ((ft.deferred_huge && (live >= soft_cap))
                && !(is_exact_frontier_step(&(*st), ft.dir_id, ft.step_idx)))
        }
        WorkItem::Dir { value: _ } => false,
    }
}

// apps/bgrep/parallel_tests.blood:3291
pub fn oracle_find_admissible(mut st: &WalkState, mut cfg: WalkRunCfg) -> Option<(usize, bool)> {
    let mut len: usize = ((*st).work_heap).len();
    if (len == 0usize) {
        return None;
    };
    let mut live: usize = live_reorder_bytes(&(*st));
    if ((live + (*st).in_flight_reserved) < cfg.caps.soft_cap) {
        return Some((
            0usize,
            oracle_is_exact(&(*st), &(((*st).work_heap)[0usize])),
        ));
    };
    if (*st).flushing && (live >= cfg.caps.hard_cap) {
        return None;
    };
    if oracle_is_exact(&(*st), &(((*st).work_heap)[0usize])) {
        return Some((0usize, true));
    };
    let mut allow_under: bool = ((live + (*st).in_flight_reserved) < cfg.caps.hard_cap);
    let mut under_idx: Option<usize> = None;
    let mut best_key: usize = usize::MAX;
    for i in 0usize..len {
        if oracle_is_exact(&(*st), &(((*st).work_heap)[i])) {
            return Some((i, true));
        };
        if allow_under
            && !(oracle_is_deferred(&(*st), &(((*st).work_heap)[i]), live, cfg.caps.soft_cap))
            && oracle_is_under(&(*st), &(((*st).work_heap)[i]))
        {
            let mut k: usize = match ((*st).work_heap)[i].clone() {
                WorkItem::Dir { value: d } => d.dfs_key,
                WorkItem::Files { value: f } => f.dfs_key,
            };
            if ((matches!(under_idx, None)) || (k < best_key)) {
                under_idx = Some(i);
                best_key = k;
            };
        };
    }
    match under_idx {
        Some(j) => Some((j, false)),
        None => None,
    }
}

// apps/bgrep/parallel_tests.blood:3313
pub fn oracle_wake_budget(mut st: &WalkState, mut cfg: WalkRunCfg, mut has_any: bool) -> usize {
    let mut qlen: usize = ((*st).work_heap).len();
    if (((qlen == 0usize) || ((*st).parked_waiters == 0usize)) || !(has_any)) {
        return 0usize;
    };
    let mut used: usize = (live_reorder_bytes(&(*st)) + (*st).in_flight_reserved);
    if (used >= cfg.caps.hard_cap) {
        return 1usize;
    };
    let mut ceiling: usize = if (used >= cfg.caps.soft_cap) {
        cfg.caps.hard_cap
    } else {
        cfg.caps.soft_cap
    };
    let mut room: usize = (ceiling - used);
    let mut by_mem: usize = if (cfg.unit_reserve > 0usize) {
        ((room / cfg.unit_reserve) + 1usize)
    } else {
        qlen
    };
    let mut cap: usize = if (qlen < by_mem) { qlen } else { by_mem };
    if ((*st).parked_waiters < cap) {
        cap = (*st).parked_waiters;
    };
    if (cap == 0usize) { 1usize } else { cap }
}

// apps/bgrep/parallel_tests.blood:3326
pub fn assert_admissible_parity(
    mut st: &mut WalkState,
    mut cfg: WalkRunCfg,
    mut do_pop: bool,
) -> Option<(PruneItemId, bool)> {
    assert_prune_min_heap(&(*st));
    let mut want: Option<(usize, bool)> = oracle_find_admissible(&(*st), cfg);
    let mut prev_len: usize = ((*st).work_heap).len();
    let mut prev_parked: usize = (*st).parked_waiters;
    let mut want_wake: usize = oracle_wake_budget(&(*st), cfg, matches!(want, Some(_)));
    assert!((admissible_wake_budget(&mut (*st), cfg) == want_wake));
    assert!(((((*st).work_heap).len() == prev_len) && ((*st).parked_waiters == prev_parked)));
    let mut got: Option<(usize, bool)> = find_admissible_index(&mut (*st), cfg, false);
    let mut same_idx: bool = match got {
        Some(gp) => match want {
            Some(wp) => {
                let (gi, ge) = gp;
                let (wi, we) = wp;
                ((gi == wi) && (ge == we))
            }
            None => false,
        },
        None => {
            matches!(want, None)
        }
    };
    assert!(same_idx);
    if !(do_pop) {
        return match want {
            Some(wp) => {
                let (wi, we) = wp;
                Some((prune_item_id(&(((*st).work_heap)[wi])), we))
            }
            None => None,
        };
    };
    let mut prev_resv: usize = (*st).in_flight_reserved;
    match want {
        Some(wp) => {
            let (wi, we) = wp;
            let mut want_id: PruneItemId = prune_item_id(&(((*st).work_heap)[wi]));
            match pop_work_item(
                &mut (*st),
                cfg,
                PopCfg {
                    cancelled: false,
                    quiet: true,
                },
            ) {
                PopOutcome::Work { item: item, .. } => {
                    let mut got_id: PruneItemId = prune_item_id(&(item));
                    assert!(prune_item_eq(got_id, want_id));
                    let mut want_resv: usize = if !(want_id.is_dir) && !(we) {
                        cfg.unit_reserve
                    } else {
                        0usize
                    };
                    assert!(((*st).in_flight_reserved == (prev_resv + want_resv)));
                    assert!(((*st).parked_waiters == prev_parked));
                    assert!((((*st).work_heap).len() == (prev_len - 1usize)));
                    Some((got_id, we))
                }
                _ => {
                    assert!(false);
                    None
                }
            }
        }
        None => {
            match pop_work_item(
                &mut (*st),
                cfg,
                PopCfg {
                    cancelled: false,
                    quiet: true,
                },
            ) {
                PopOutcome::Wait => {
                    assert!(((*st).in_flight_reserved == prev_resv));
                    assert!(((*st).parked_waiters == (prev_parked + 1usize)));
                    assert!((((*st).work_heap).len() == prev_len));
                }
                _ => {
                    assert!(false)
                }
            };
            None
        }
    }
}

// apps/bgrep/parallel_tests.blood:3388
pub fn assert_pop_some(
    mut res: Option<(PruneItemId, bool)>,
    mut is_dir: bool,
    mut dir_id: u32,
    mut step_idx: u32,
    mut batch_idx: u32,
    mut is_exact: bool,
) -> () {
    match res {
        Some(pair) => {
            let (id, exact) = pair;
            assert!(
                (((((id.is_dir == is_dir) && (id.dir_id == dir_id)) && (id.step_idx == step_idx))
                    && (id.batch_idx == batch_idx))
                    && (exact == is_exact))
            );
        }
        None => {
            assert!(false)
        }
    };
}

// apps/bgrep/parallel_tests.blood:3398
/// reorder_sink heap-pruned admission and wake budget match linear-scan oracle
#[test]
fn test_parallel_tests_3398() -> Result<(), TestError> {
    let mut opts: Options = Options_new();
    opts.sort_mode = SortMode::Path;
    let mut cfg: WalkRunCfg = make_prune_cfg(100usize, 200usize, 10usize);
    let mut wide: WalkState = make_prune_state(ROOT_DFS_HI);
    let mut wide_subs: Vec<PendingChildDir> = Vec::<PendingChildDir>::with_capacity(1201usize);
    for i in 0u32..1201u32 {
        (wide_subs).push(make_prune_child_dir(i));
    }
    publish_prune_dir(
        &mut (wide),
        0u32,
        0u32,
        wide_subs.clone(),
        vec![],
        1201u32,
        false,
        &(opts),
    );
    wide.parked_waiters = 4usize;
    assert_pop_some(
        assert_admissible_parity(&mut (wide), cfg, true),
        true,
        1u32,
        0u32,
        0u32,
        true,
    );
    assert!(((wide.work_heap).len() == 1200usize));
    wide.frontier = vec![
        FrontierFrame {
            dir_id: 0u32,
            step_idx: 1u32,
        },
        FrontierFrame {
            dir_id: 1u32,
            step_idx: 0u32,
        },
    ];
    wide.buffered_bytes = 100usize;
    assert!(matches!(
        assert_admissible_parity(&mut (wide), cfg, true),
        None
    ));
    publish_prune_dir(
        &mut (wide),
        1u32,
        1u32,
        vec![],
        vec![make_prune_file_batch(0u32), make_prune_file_batch(1u32)],
        2u32,
        true,
        &(opts),
    );
    assert_pop_some(
        assert_admissible_parity(&mut (wide), cfg, true),
        false,
        1u32,
        0u32,
        0u32,
        true,
    );
    wide.buffered_bytes = 200usize;
    assert!(matches!(
        assert_admissible_parity(&mut (wide), cfg, false),
        None
    ));
    wide.buffered_bytes = 100usize;
    assert_pop_some(
        assert_admissible_parity(&mut (wide), cfg, true),
        false,
        1u32,
        1u32,
        1u32,
        false,
    );
    assert!(matches!(
        assert_admissible_parity(&mut (wide), cfg, true),
        None
    ));
    let mut mid: WalkState = make_prune_state(ROOT_DFS_HI);
    let mut mid_batches: Vec<FileBatch> = Vec::<FileBatch>::with_capacity(1200usize);
    for i in 0u32..1200u32 {
        (mid_batches).push(make_prune_file_batch(i));
    }
    publish_prune_dir(
        &mut (mid),
        0u32,
        0u32,
        vec![],
        mid_batches.clone(),
        1200u32,
        false,
        &(opts),
    );
    mid.frontier = vec![FrontierFrame {
        dir_id: 0u32,
        step_idx: 600u32,
    }];
    mid.buffered_bytes = 100usize;
    mid.parked_waiters = 3usize;
    assert_pop_some(
        assert_admissible_parity(&mut (mid), cfg, true),
        false,
        0u32,
        600u32,
        600u32,
        true,
    );
    mid.buffered_bytes = 200usize;
    assert!(matches!(
        assert_admissible_parity(&mut (mid), cfg, false),
        None
    ));
    mid.buffered_bytes = 100usize;
    assert_pop_some(
        assert_admissible_parity(&mut (mid), cfg, true),
        false,
        0u32,
        601u32,
        601u32,
        false,
    );
    let mut sib: WalkState = make_prune_state(ROOT_DFS_HI);
    publish_prune_dir(
        &mut (sib),
        0u32,
        0u32,
        vec![
            make_prune_child_dir(0u32),
            make_prune_child_dir(1u32),
            make_prune_child_dir(2u32),
        ],
        vec![],
        3u32,
        false,
        &(opts),
    );
    publish_prune_dir(
        &mut (sib),
        1u32,
        1u32,
        vec![],
        vec![make_prune_file_batch(0u32)],
        1u32,
        false,
        &(opts),
    );
    sib.frontier = vec![FrontierFrame {
        dir_id: 0u32,
        step_idx: 1u32,
    }];
    sib.buffered_bytes = 100usize;
    sib.parked_waiters = 2usize;
    assert_pop_some(
        assert_admissible_parity(&mut (sib), cfg, true),
        true,
        2u32,
        0u32,
        0u32,
        true,
    );
    assert_pop_some(
        assert_admissible_parity(&mut (sib), cfg, true),
        true,
        3u32,
        0u32,
        0u32,
        false,
    );
    assert!(matches!(
        assert_admissible_parity(&mut (sib), cfg, true),
        None
    ));
    let mut deep: WalkState = make_prune_state(16usize);
    for d in 0u32..40u32 {
        publish_prune_dir(
            &mut (deep),
            d,
            d,
            vec![make_prune_child_dir(0u32)],
            vec![make_prune_file_batch(1u32)],
            2u32,
            false,
            &(opts),
        );
    }
    publish_prune_dir(
        &mut (deep),
        40u32,
        40u32,
        vec![],
        vec![make_prune_file_batch(0u32), make_prune_file_batch(1u32)],
        2u32,
        false,
        &(opts),
    );
    (deep.work_heap).clear();
    for d in 30u32..40u32 {
        work_heap_push(
            &mut (deep.work_heap),
            make_prune_file_task(d, 0usize, 1u32, 0u32, false),
        );
    }
    work_heap_push(
        &mut (deep.work_heap),
        make_prune_file_task(40u32, 0usize, 1u32, 1u32, false),
    );
    work_heap_push(
        &mut (deep.work_heap),
        make_prune_file_task(40u32, 0usize, 0u32, 0u32, false),
    );
    work_heap_push(
        &mut (deep.work_heap),
        make_prune_file_task(1u32, 1usize, 1u32, 0u32, false),
    );
    work_heap_push(
        &mut (deep.work_heap),
        make_prune_file_task(0u32, 5usize, 1u32, 0u32, false),
    );
    deep.frontier = vec![FrontierFrame {
        dir_id: 40u32,
        step_idx: 0u32,
    }];
    deep.pending_units = 200usize;
    deep.parked_waiters = 4usize;
    deep.buffered_bytes = 200usize;
    assert_pop_some(
        assert_admissible_parity(&mut (deep), cfg, false),
        false,
        40u32,
        0u32,
        0u32,
        true,
    );
    deep.buffered_bytes = 100usize;
    assert_pop_some(
        assert_admissible_parity(&mut (deep), cfg, true),
        false,
        40u32,
        0u32,
        0u32,
        true,
    );
    deep.buffered_bytes = 200usize;
    assert!(matches!(
        assert_admissible_parity(&mut (deep), cfg, false),
        None
    ));
    deep.buffered_bytes = 100usize;
    assert_pop_some(
        assert_admissible_parity(&mut (deep), cfg, true),
        false,
        40u32,
        1u32,
        1u32,
        false,
    );
    assert!(matches!(
        assert_admissible_parity(&mut (deep), cfg, true),
        None
    ));
    let mut zero: WalkState = make_prune_state(0usize);
    publish_prune_dir(
        &mut (zero),
        0u32,
        0u32,
        vec![make_prune_child_dir(0u32)],
        vec![make_prune_file_batch(1u32)],
        2u32,
        false,
        &(opts),
    );
    publish_prune_dir(
        &mut (zero),
        1u32,
        1u32,
        vec![],
        vec![make_prune_file_batch(0u32), make_prune_file_batch(1u32)],
        2u32,
        false,
        &(opts),
    );
    (zero.work_heap).clear();
    work_heap_push(
        &mut (zero.work_heap),
        make_prune_file_task(0u32, 0usize, 1u32, 0u32, false),
    );
    work_heap_push(
        &mut (zero.work_heap),
        make_prune_file_task(1u32, 0usize, 1u32, 1u32, false),
    );
    work_heap_push(
        &mut (zero.work_heap),
        make_prune_file_task(1u32, 0usize, 0u32, 0u32, false),
    );
    zero.frontier = vec![FrontierFrame {
        dir_id: 1u32,
        step_idx: 0u32,
    }];
    zero.pending_units = 10usize;
    zero.parked_waiters = 2usize;
    zero.buffered_bytes = 100usize;
    assert_pop_some(
        assert_admissible_parity(&mut (zero), cfg, true),
        false,
        1u32,
        0u32,
        0u32,
        true,
    );
    assert_pop_some(
        assert_admissible_parity(&mut (zero), cfg, true),
        false,
        1u32,
        1u32,
        1u32,
        false,
    );
    assert!(matches!(
        assert_admissible_parity(&mut (zero), cfg, true),
        None
    ));
    let mut dup: WalkState = make_prune_state(0usize);
    let mut dup_batches: Vec<FileBatch> = vec![];
    for i in 0u32..4u32 {
        (dup_batches).push(make_prune_file_batch(i));
    }
    publish_prune_dir(
        &mut (dup),
        0u32,
        0u32,
        vec![],
        dup_batches.clone(),
        4u32,
        false,
        &(opts),
    );
    (dup.work_heap).clear();
    work_heap_push(
        &mut (dup.work_heap),
        make_prune_file_task(0u32, 0usize, 1u32, 1u32, false),
    );
    work_heap_push(
        &mut (dup.work_heap),
        make_prune_file_task(0u32, 0usize, 2u32, 2u32, false),
    );
    work_heap_push(
        &mut (dup.work_heap),
        make_prune_file_task(0u32, 0usize, 0u32, 0u32, false),
    );
    work_heap_push(
        &mut (dup.work_heap),
        make_prune_file_task(0u32, 0usize, 0u32, 9u32, false),
    );
    dup.frontier = vec![FrontierFrame {
        dir_id: 0u32,
        step_idx: 0u32,
    }];
    dup.pending_units = 10usize;
    dup.parked_waiters = 2usize;
    dup.buffered_bytes = 100usize;
    assert_pop_some(
        assert_admissible_parity(&mut (dup), cfg, true),
        false,
        0u32,
        0u32,
        0u32,
        true,
    );
    let mut tied: WalkState = make_prune_state(1000usize);
    let mut tied_batches: Vec<FileBatch> = vec![];
    for i in 0u32..9u32 {
        (tied_batches).push(make_prune_file_batch(i));
    }
    publish_prune_dir(
        &mut (tied),
        0u32,
        0u32,
        vec![],
        tied_batches.clone(),
        9u32,
        false,
        &(opts),
    );
    (tied.work_heap).clear();
    work_heap_push(
        &mut (tied.work_heap),
        make_prune_file_task(0u32, 100usize, 1u32, 1u32, true),
    );
    work_heap_push(
        &mut (tied.work_heap),
        make_prune_file_task(0u32, 300usize, 3u32, 30u32, false),
    );
    work_heap_push(
        &mut (tied.work_heap),
        make_prune_file_task(0u32, 200usize, 2u32, 20u32, false),
    );
    work_heap_push(
        &mut (tied.work_heap),
        make_prune_file_task(0u32, 300usize, 3u32, 31u32, false),
    );
    work_heap_push(
        &mut (tied.work_heap),
        make_prune_file_task(0u32, 300usize, 3u32, 32u32, false),
    );
    work_heap_push(
        &mut (tied.work_heap),
        make_prune_file_task(0u32, 200usize, 2u32, 21u32, false),
    );
    tied.frontier = vec![FrontierFrame {
        dir_id: 0u32,
        step_idx: 0u32,
    }];
    tied.pending_units = 10usize;
    tied.parked_waiters = 3usize;
    tied.buffered_bytes = 100usize;
    assert_pop_some(
        assert_admissible_parity(&mut (tied), cfg, true),
        false,
        0u32,
        2u32,
        20u32,
        false,
    );
    assert_pop_some(
        assert_admissible_parity(&mut (tied), cfg, true),
        false,
        0u32,
        2u32,
        21u32,
        false,
    );
    let _ = assert_admissible_parity(&mut (tied), cfg, true);
    let mut def_st: WalkState = make_prune_state(1000usize);
    let mut def_batches: Vec<FileBatch> = vec![];
    for i in 0u32..9u32 {
        (def_batches).push(make_prune_file_batch(i));
    }
    publish_prune_dir(
        &mut (def_st),
        0u32,
        0u32,
        vec![],
        def_batches.clone(),
        9u32,
        false,
        &(opts),
    );
    (def_st.work_heap).clear();
    work_heap_push(
        &mut (def_st.work_heap),
        make_prune_file_task(0u32, 100usize, 1u32, 1u32, true),
    );
    work_heap_push(
        &mut (def_st.work_heap),
        make_prune_file_task(0u32, 300usize, 3u32, 3u32, false),
    );
    work_heap_push(
        &mut (def_st.work_heap),
        make_prune_file_task(0u32, 200usize, 2u32, 2u32, true),
    );
    work_heap_push(
        &mut (def_st.work_heap),
        make_prune_file_task(0u32, 300usize, 3u32, 4u32, false),
    );
    work_heap_push(
        &mut (def_st.work_heap),
        make_prune_file_task(0u32, 300usize, 3u32, 5u32, false),
    );
    work_heap_push(
        &mut (def_st.work_heap),
        make_prune_file_task(0u32, 200usize, 2u32, 6u32, false),
    );
    def_st.frontier = vec![FrontierFrame {
        dir_id: 0u32,
        step_idx: 0u32,
    }];
    def_st.pending_units = 10usize;
    def_st.parked_waiters = 3usize;
    def_st.buffered_bytes = 100usize;
    assert_pop_some(
        assert_admissible_parity(&mut (def_st), cfg, true),
        false,
        0u32,
        2u32,
        6u32,
        false,
    );
    def_st.buffered_bytes = 50usize;
    def_st.in_flight_reserved = 60usize;
    assert_pop_some(
        assert_admissible_parity(&mut (def_st), cfg, true),
        false,
        0u32,
        1u32,
        1u32,
        false,
    );
    work_heap_push(
        &mut (def_st.work_heap),
        make_prune_file_task(0u32, 0usize, 0u32, 0u32, true),
    );
    def_st.buffered_bytes = 250usize;
    def_st.in_flight_reserved = 0usize;
    assert_pop_some(
        assert_admissible_parity(&mut (def_st), cfg, true),
        false,
        0u32,
        0u32,
        0u32,
        true,
    );
    let mut edge: WalkState = make_prune_state(10usize);
    publish_prune_dir(
        &mut (edge),
        0u32,
        0u32,
        vec![make_prune_child_dir(0u32), make_prune_child_dir(1u32)],
        vec![],
        2u32,
        false,
        &(opts),
    );
    publish_prune_dir(
        &mut (edge),
        2u32,
        1u32,
        vec![],
        vec![
            make_prune_file_batch(0u32),
            make_prune_file_batch(1u32),
            make_prune_file_batch(2u32),
        ],
        3u32,
        false,
        &(opts),
    );
    edge.parked_waiters = 2usize;
    assert_pop_some(
        assert_admissible_parity(&mut (edge), cfg, true),
        true,
        1u32,
        0u32,
        0u32,
        true,
    );
    edge.frontier = vec![
        FrontierFrame {
            dir_id: 0u32,
            step_idx: 1u32,
        },
        FrontierFrame {
            dir_id: 1u32,
            step_idx: 0u32,
        },
    ];
    edge.buffered_bytes = 100usize;
    assert!(matches!(
        assert_admissible_parity(&mut (edge), cfg, false),
        None
    ));
    work_heap_push(&mut (edge.work_heap), make_prune_dir_task(1u32, 0usize));
    edge.buffered_bytes = 150usize;
    edge.in_flight_reserved = 60usize;
    edge.flushing = true;
    assert_pop_some(
        assert_admissible_parity(&mut (edge), cfg, false),
        true,
        1u32,
        0u32,
        0u32,
        true,
    );
    edge.buffered_bytes = 200usize;
    edge.in_flight_reserved = 0usize;
    assert!(matches!(
        assert_admissible_parity(&mut (edge), cfg, false),
        None
    ));
    edge.flushing = false;
    assert_pop_some(
        assert_admissible_parity(&mut (edge), cfg, false),
        true,
        1u32,
        0u32,
        0u32,
        true,
    );
    edge.parked_waiters = 0usize;
    assert_pop_some(
        assert_admissible_parity(&mut (edge), cfg, false),
        true,
        1u32,
        0u32,
        0u32,
        true,
    );
    edge.parked_waiters = 2usize;
    edge.frontier = vec![FrontierFrame {
        dir_id: 0u32,
        step_idx: 1u32,
    }];
    assert_pop_some(
        assert_admissible_parity(&mut (edge), cfg, false),
        true,
        2u32,
        0u32,
        0u32,
        true,
    );
    edge.frontier = vec![];
    edge.buffered_bytes = 0usize;
    assert_pop_some(
        assert_admissible_parity(&mut (edge), cfg, false),
        true,
        1u32,
        0u32,
        0u32,
        false,
    );
    edge.buffered_bytes = 100usize;
    assert!(matches!(
        assert_admissible_parity(&mut (edge), cfg, false),
        None
    ));
    Ok(())
}

// apps/bgrep/parallel_tests.blood:3577
pub fn unwrap_walk_done(mut step: WalkFileStep) -> Result<FileHit, i32> {
    match step.clone() {
        WalkFileStep::Done { res: res } => res.clone(),
        WalkFileStep::Huge { fd: fd, .. } => {
            std_os_close_quiet(fd.clone());
            Err(sys::EINVAL)
        }
    }
}

// apps/bgrep/parallel_tests.blood:3584
pub fn assert_par_step_matches_seq(
    mut dir: &std_os_DirFd,
    mut name: &str,
    mut shown_str: &str,
    mut args: &Vec<String>,
    mut trust_short: bool,
) -> Result<(FileHit, String), Malformed> {
    Ok({
        let mut opts: Options = match (|| -> Result<_, Fault> { Ok({ (argv_opts(&(*args)))? }) })()
        {
            Ok(value) => value,
            Err(_) => {
                assert!(false);
                return Ok((no_hit(), "".to_owned()));
            }
        };
        let mut engine: Engine =
            match (|| -> Result<_, rx_Refused> { Ok({ (Engine_new(&(opts)))? }) })() {
                Ok(value) => value,
                Err(_) => {
                    assert!(false);
                    return Ok((no_hit(), "".to_owned()));
                }
            };
        let mut shape: Shape = file_shape(&(opts));
        let mut fcfg: WalkFileCfg = WalkFileCfg {
            color: false,
            shape: shape,
            early_64k: is_early_stream(&(opts), shape),
            sink_mode: SinkMode::Buffer,
            expect_reg: false,
            trust_short: false,
            allow_mmap: false,
        };
        assert!(
            (((!(opts.search_zip) && !(opts.null_data)) && !(fcfg.early_64k))
                && is_direct_human(&(opts), fcfg.color, fcfg.shape))
        );
        let mut names: Bytes = Vec::<u8>::with_capacity(((*name).len() + 1usize));
        (names).extend_from_slice((name).as_bytes());
        (names).push(0u8);
        let mut shown_buf: Bytes = Vec::<u8>::with_capacity((*shown_str).len());
        (shown_buf).extend_from_slice((shown_str).as_bytes());
        let mut p_scratch: Bytes = Vec::<u8>::new();
        let mut p_out: Bytes = Vec::<u8>::new();
        let mut p_ctx: Ctx = Ctx_new(0, 0);
        let mut p_log: FragmentLog = FragmentLog {
            rows: Vec::<u8>::new(),
            dir_rows: Vec::<u8>::new(),
            dirty: false,
        };
        let mut p_res: Result<FileHit, i32> = unwrap_walk_done(par_walked_step(
            &(*dir),
            &(names),
            0usize,
            (*name).len(),
            &mut (shown_buf),
            &(opts),
            &(engine),
            fcfg,
            trust_short,
            b"",
            &mut (p_scratch),
            &mut (p_out),
            &mut (p_ctx),
            &mut (p_log),
        ));
        let mut s_scratch: Bytes = Vec::<u8>::new();
        let mut s_out: Bytes = Vec::<u8>::new();
        let mut s_ctx: Ctx = Ctx_new(0, 0);
        let mut s_log: FragmentLog = FragmentLog {
            rows: Vec::<u8>::new(),
            dir_rows: Vec::<u8>::new(),
            dirty: false,
        };
        let mut s_res: Result<FileHit, i32> = unwrap_walk_done(search_walked_in_dir(
            &(*dir),
            &(names),
            0usize,
            (*name).len(),
            &((shown_buf).as_slice()),
            &(opts),
            &(engine),
            fcfg,
            b"",
            &mut (s_scratch),
            &mut (s_out),
            &mut (s_ctx),
            &mut (s_log),
        ));
        match (p_res.clone(), s_res.clone()) {
            (Ok(ph), Ok(sh)) => {
                assert!((ph.matched == sh.matched));
                assert!((ph.matched_lines == sh.matched_lines));
                assert!((ph.matches == sh.matches));
                assert!((ph.searched == sh.searched));
                assert!(std_bytes_eq(&((p_out).as_slice()), &((s_out).as_slice())));
                (ph, (utf8(&(p_out)))?)
            }
            _ => {
                assert!(false);
                (no_hit(), "".to_owned())
            }
        }
    })
}

// apps/bgrep/parallel_tests.blood:3630
/// par_walked_step matches search_walked_in_dir on all binary layouts
#[test]
fn test_parallel_tests_3630() -> Result<(), TestError> {
    {
        let _layers = layer("std.sys.SystemFs,std.os.Libc,std.tasks.Tasks.Deterministic");
        {
            let mut root: String =
                (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_par_bin".to_owned()))?;
            defer!(t_cleanup(&(root)));
            (std_sys_Fs_write(&(std_path_join(&(root), "line1.bin")), b"foo\x00bar\n"))?;
            (std_sys_Fs_write(&(std_path_join(&(root), "pre_hit.bin")), b"foo\n\x00bar\n"))?;
            (std_sys_Fs_write(&(std_path_join(&(root), "pre_miss.bin")), b"zzz\n\x00foo\n"))?;
            let mut mid: Vec<u8> = Vec::<u8>::with_capacity(9200usize);
            (mid).extend_from_slice(b"foo\n");
            for _i in 0..9000 {
                (mid).push(b'x');
            }
            (mid).push(0u8);
            (std_sys_Fs_write(&(std_path_join(&(root), "mid.bin")), &(mid)))?;
            let mut late: Vec<u8> = Vec::<u8>::with_capacity(70100usize);
            (late).extend_from_slice(b"foo\n");
            for _i in 0..70000 {
                (late).push(b'x');
            }
            (late).push(b'\n');
            (late).push(0u8);
            (std_sys_Fs_write(&(std_path_join(&(root), "late.bin")), &(late)))?;
            let mut dir: std_os_DirFd = (std_os_DirFd_open_dir_bytes(root.to_owned()))?;
            defer!(std_os_DirFd_close_quiet(dir.clone()));
            let mut flags: [bool; 2] = [false, true];
            for fi in 0..2 {
                let mut ts: bool = (flags)[fi];
                let (h1, o1) = (assert_par_step_matches_seq(
                    &(dir),
                    "line1.bin",
                    "line1.bin",
                    &(vec!["--no-line-number".to_owned(), "foo".to_owned()]),
                    ts,
                ))?;
                assert!((!(h1.matched) && (o1.len() == 0usize)));
                let (h2, o2) = (assert_par_step_matches_seq(
                    &(dir),
                    "pre_hit.bin",
                    "pre_hit.bin",
                    &(vec!["--no-line-number".to_owned(), "foo".to_owned()]),
                    ts,
                ))?;
                assert!(((h2.matched && (o2).contains("foo")) && (o2).contains("binary")));
                let (h3, o3) = (assert_par_step_matches_seq(
                    &(dir),
                    "pre_miss.bin",
                    "pre_miss.bin",
                    &(vec!["--no-line-number".to_owned(), "foo".to_owned()]),
                    ts,
                ))?;
                assert!((!(h3.matched) && (o3.len() == 0usize)));
                let (h4, o4) = (assert_par_step_matches_seq(
                    &(dir),
                    "mid.bin",
                    "mid.bin",
                    &(vec!["--no-line-number".to_owned(), "foo".to_owned()]),
                    ts,
                ))?;
                assert!((!(h4.matched) && (o4.len() == 0usize)));
                let (h5, o5) = (assert_par_step_matches_seq(
                    &(dir),
                    "late.bin",
                    "late.bin",
                    &(vec!["--no-line-number".to_owned(), "foo".to_owned()]),
                    ts,
                ))?;
                assert!((h5.matched && (o5).contains("foo")));
                let (hb1, ob1) = (assert_par_step_matches_seq(
                    &(dir),
                    "line1.bin",
                    "line1.bin",
                    &(vec![
                        "--binary".to_owned(),
                        "--no-line-number".to_owned(),
                        "foo".to_owned(),
                    ]),
                    ts,
                ))?;
                assert!((hb1.matched && (ob1).contains("binary")));
                let (hb3, ob3) = (assert_par_step_matches_seq(
                    &(dir),
                    "pre_miss.bin",
                    "pre_miss.bin",
                    &(vec![
                        "--binary".to_owned(),
                        "--no-line-number".to_owned(),
                        "foo".to_owned(),
                    ]),
                    ts,
                ))?;
                assert!((hb3.matched && (ob3).contains("binary")));
                let _ = (assert_par_step_matches_seq(
                    &(dir),
                    "line1.bin",
                    "line1.bin",
                    &(vec![
                        "-v".to_owned(),
                        "--no-line-number".to_owned(),
                        "foo".to_owned(),
                    ]),
                    ts,
                ))?;
                let _ = (assert_par_step_matches_seq(
                    &(dir),
                    "pre_miss.bin",
                    "pre_miss.bin",
                    &(vec![
                        "-v".to_owned(),
                        "--no-line-number".to_owned(),
                        "foo".to_owned(),
                    ]),
                    ts,
                ))?;
            }
        }
    };
    Ok(())
}

// apps/bgrep/parallel_tests.blood:3689
pub fn run_stream_huge_zero(
    mut carry_bytes: &[u8],
    mut args: &Vec<String>,
    mut sub_batch_cap: usize,
    mut cancel_before: bool,
) -> Result<(bool, usize, String, String), Many> {
    Ok({
        let mut opts: Options = (argv_opts(&(*args)))?;
        let mut engine: Engine = (Engine_new(&(opts)))?;
        let mut run: SortedRun = SortedRun {
            shown_prefix: Vec::<u8>::new(),
            glob_prefix: Vec::<u8>::new(),
            opts: opts.clone(),
            engine: engine.clone(),
        };
        let mut cfg: WalkRunCfg = WalkRunCfg {
            color: false,
            sink_mode: SinkMode::Buffer,
            caps: ReorderCaps {
                soft_cap: 65536usize,
                hard_cap: 131072usize,
                flush_bytes: 65536usize,
            },
            sub_batch_cap: sub_batch_cap,
            unit_reserve: 64usize,
            max_free_bufs: 1usize,
        };
        let mut slot: DirSlot = new_dir_slot(0u32, 0u32, 0usize, ROOT_DFS_HI);
        slot.listed = true;
        slot.plan = vec![PlanStep::Files { batch_idx: 0u32 }];
        slot.batches = vec![None];
        slot.batch_done = vec![false];
        let mut init_st: WalkState = WalkState {
            dirs: vec![slot.clone()],
            dig_bank: walk_DigBank_new(),
            work_heap: vec![],
            frontier: vec![FrontierFrame {
                dir_id: 0u32,
                step_idx: 0u32,
            }],
            coalesce_out: Vec::<u8>::new(),
            spare_out: Vec::<u8>::new(),
            free_bufs: vec![],
            coalesce_err: vec![],
            in_flight_reserved: 64usize,
            pending_units: 1usize,
            buffered_bytes: 0,
            active_flush_bytes: 0,
            peak_buffered_bytes: 0,
            parked_waiters: 0,
            flushing: false,
            printed_any: false,
            totals: Totals {
                searches: 0,
                matched_files: 0,
                bytes: 0,
                lines: 0,
                matches: 0,
                bytes_printed: 0,
                elapsed_ns: 0,
            },
            matched: false,
            had_error: false,
            epipe: false,
            write_errno: 0,
            flushes_done: 0,
            heap_scan_queue: vec![],
        };
        let mut fd: std_os_Fd = (std_os_open("/dev/null".to_owned(), sys::O_RDONLY, 0u32))?;
        let mut pool: SortedPool = SortedPool {
            mutex: std_sync_Mutex_new(init_st.clone()),
            wake: std_sync_Channel_unbounded(),
            captured: std_sync_Mutex_new(Vec::<u8>::new()),
            cfg: cfg,
        };
        let mut scratch: Bytes = Vec::<u8>::new();
        (scratch).extend_from_slice(carry_bytes);
        let mut w: SortedWorker = SortedWorker {
            list: SortedListBufs {
                dent: Vec::<u8>::new(),
                names: Vec::<u8>::new(),
                spans: vec![],
            },
            scratch: scratch.clone(),
            ctx: Ctx_new(0usize, 0usize),
            log: FragmentLog {
                rows: Vec::<u8>::new(),
                dir_rows: Vec::<u8>::new(),
                dirty: false,
            },
        };
        let mut out: Bytes = Vec::<u8>::new();
        let mut prog: SortedStreamProg = SortedStreamProg {
            first_seen: false,
            starts_sep: false,
        };
        let mut matched: bool = false;
        let mut out_len: usize = 0usize;
        let mut out_s: String = "".to_owned();
        let mut err_code: i32 = 0;
        std::thread::scope(|scope| {
            let mut tok: std_tasks_CancelToken = std_tasks_scope_token();
            if cancel_before {
                (tok).cancel();
            };
            let mut res: Result<FileHit, i32> = match (|| -> Result<_, Many> {
                Ok({
                    Ok((stream_walked_huge_sorted(
                        b"zero",
                        SortedHugeJob {
                            fd: fd.clone(),
                            size: 0usize,
                            dir_id: 0u32,
                            batch_idx: 0u32,
                        },
                        &(run),
                        &(pool),
                        &(tok),
                        &mut (w),
                        &mut (out),
                        &mut (prog),
                        false,
                    ))?)
                })
            })() {
                Ok(value) => value,
                Err(Many::Errno(Errno { code: code })) => Err(code),
                Err(Many::NotFound(NotFound {})) => Err(sys::EINVAL),
                Err(e) => unreachable!("{e:?}"),
            };
            match res.clone() {
                Ok(hit) => {
                    matched = hit.matched;
                    out_len = (out).len();
                    out_s = String::from_utf8_lossy(&((out).as_slice())).into_owned();
                }
                Err(code) => {
                    err_code = code;
                }
            };
        });
        let SortedPool {
            mutex: wm,
            wake: wc,
            captured: cap,
            cfg: _c,
        } = pool.clone();
        (wc).close();
        let _ = std_sync_Channel_into_vec(wc.clone());
        let mut cap_bytes: Bytes = std_sync_Mutex_into_inner(cap.clone());
        let mut final_st: WalkState = std_sync_Mutex_into_inner(wm.clone());
        drain_frontier_into_coalesce(&mut (final_st), &(opts), usize::MAX, cfg.max_free_bufs);
        for msg in (final_st.coalesce_err).iter().cloned() {
            std_sys_Stdio_eprintln(msg.to_owned());
        }
        (cap_bytes).extend_from_slice(&((final_st.coalesce_out).as_slice()));
        let mut pub_s: String = String::from_utf8_lossy(&((cap_bytes).as_slice())).into_owned();
        assert!((err_code == 0));
        (matched, out_len, out_s.to_owned(), pub_s.to_owned())
    })
}

// apps/bgrep/parallel_tests.blood:3773
pub fn par_spawn_fifo_writer(
    mut root: &str,
    mut fifo_name: &str,
    mut src_name: &str,
) -> Result<(), IoError> {
    Ok({
        let mut fifo: String = std_path_join(root, fifo_name);
        let mut src: String = std_path_join(root, src_name);
        let mut mk: std_sys_Command = std_sys_command("/usr/bin/env");
        std_sys_arg(&mut (mk), "sh");
        std_sys_arg(&mut (mk), "-c");
        std_sys_arg(
            &mut (mk),
            &(format!(
                "mkfifo '{}' && ( ( cat '{}' > '{}' ) </dev/null >/dev/null 2>&1 & )",
                fifo, src, fifo
            )),
        );
        let mut out: std_sys_Output = (std_sys_Process_run_status(mk.clone()))?;
        assert!(matches!(out.status, std_sys_Exit::Code { code: 0u8 }));
    })
}

// apps/bgrep/parallel_tests.blood:3784
pub fn run_try_inline_batch_once(
    mut root: &str,
    mut fifo_name: &str,
    mut reg_name: &str,
    mut kinds: &[std_sys_FileKind],
    mut args: &Vec<String>,
    mut sub_batch_cap: usize,
) -> Result<InlineBatch, Many> {
    Ok({
        let mut opts: Options = (argv_opts(&(*args)))?;
        let mut engine: Engine = (Engine_new(&(opts)))?;
        let mut root_dir: std_os_DirFd = (std_os_DirFd_open_dir_bytes(root.to_owned()))?;
        defer!(std_os_DirFd_close_quiet(root_dir.clone()));
        let (names, spans) =
            make_files_reopen_batch(&([(fifo_name).to_owned(), (reg_name).to_owned()]), &(kinds));
        let mut fb: FileBatch = FileBatch {
            names: names.clone(),
            spans: spans.clone(),
            order_pos: 0u32,
        };
        let mut init_st: WalkState = WalkState {
            dirs: vec![],
            dig_bank: walk_DigBank_new(),
            work_heap: vec![],
            frontier: vec![],
            coalesce_out: Vec::<u8>::new(),
            spare_out: Vec::<u8>::new(),
            free_bufs: vec![],
            coalesce_err: vec![],
            buffered_bytes: 0,
            in_flight_reserved: 0,
            active_flush_bytes: 0,
            peak_buffered_bytes: 0,
            pending_units: 0,
            parked_waiters: 0,
            flushing: false,
            printed_any: false,
            totals: Totals {
                searches: 0,
                matched_files: 0,
                bytes: 0,
                lines: 0,
                matches: 0,
                bytes_printed: 0,
                elapsed_ns: 0,
            },
            matched: false,
            had_error: false,
            epipe: false,
            write_errno: 0,
            flushes_done: 0,
            heap_scan_queue: vec![],
        };
        let mut cfg: WalkRunCfg = WalkRunCfg {
            color: false,
            sink_mode: SinkMode::Buffer,
            caps: ReorderCaps {
                soft_cap: 65536usize,
                hard_cap: 131072usize,
                flush_bytes: 65536usize,
            },
            sub_batch_cap: sub_batch_cap,
            unit_reserve: 64usize,
            max_free_bufs: 1usize,
        };
        let mut run: SortedRun = SortedRun {
            shown_prefix: Vec::<u8>::new(),
            glob_prefix: Vec::<u8>::new(),
            opts: opts.clone(),
            engine: engine.clone(),
        };
        let mut pool: SortedPool = SortedPool {
            mutex: std_sync_Mutex_new(init_st.clone()),
            wake: std_sync_Channel_unbounded(),
            captured: std_sync_Mutex_new(Vec::<u8>::new()),
            cfg: cfg,
        };
        let mut worker: SortedWorker = SortedWorker {
            list: SortedListBufs {
                dent: Vec::<u8>::new(),
                names: Vec::<u8>::new(),
                spans: vec![],
            },
            scratch: Vec::<u8>::new(),
            ctx: Ctx_new(0usize, 0usize),
            log: FragmentLog {
                rows: Vec::<u8>::new(),
                dir_rows: Vec::<u8>::new(),
                dirty: false,
            },
        };
        let mut result: InlineBatch = InlineBatch::Bail;
        std::thread::scope(|scope| {
            let mut tok: std_tasks_CancelToken = std_tasks_scope_token();
            result = try_inline_batch(
                &(root_dir),
                b"",
                &(fb),
                Vec::<u8>::new(),
                &(run),
                &(pool),
                &(tok),
                &mut (worker),
            );
        });
        let SortedPool {
            mutex: wm,
            wake: wc,
            captured: cap,
            cfg: _c,
        } = pool.clone();
        (wc).close();
        let _ = std_sync_Channel_into_vec(wc.clone());
        let _ = std_sync_Mutex_into_inner(wm.clone());
        let _ = std_sync_Mutex_into_inner(cap.clone());
        result.clone()
    })
}

// apps/bgrep/parallel_tests.blood:3841
/// par_walked_step inlines Load.HugeBom for a UTF-16LE BOM regular file
#[test]
fn test_parallel_tests_3841() -> Result<(), TestError> {
    {
        let _layers = layer("std.sys.SystemFs,std.os.Libc,std.tasks.Tasks.Deterministic");
        {
            let mut root: String =
                (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_par_hugebom".to_owned()))?;
            defer!(t_cleanup(&(root)));
            let mut raw: Bytes = Vec::<u8>::with_capacity(620_000usize);
            (raw).push(0xFFu8);
            (raw).push(0xFEu8);
            let mut i: usize = 0;
            while (i < 300_000usize) {
                (raw).push(b'x');
                (raw).push(0u8);
                if ((i % 63usize) == 62usize) {
                    (raw).push(b'\n');
                    (raw).push(0u8);
                };
                i = (i + 1);
            }
            (raw).push(b'\n');
            (raw).push(0u8);
            (raw).extend_from_slice(b"f\x00o\x00o\x00\n\x00");
            (std_sys_Fs_write(&(std_path_join(&(root), "bom16.txt")), &((raw).into_vec())))?;
            let mut dir: std_os_DirFd = (std_os_DirFd_open_dir_bytes(root.to_owned()))?;
            defer!(std_os_DirFd_close_quiet(dir.clone()));
            let mut flags: [bool; 2] = [false, true];
            for fi in 0..2 {
                let mut ts: bool = (flags)[fi];
                let (hit, out) = (assert_par_step_matches_seq(
                    &(dir),
                    "bom16.txt",
                    "bom16.txt",
                    &(vec!["--no-line-number".to_owned(), "foo".to_owned()]),
                    ts,
                ))?;
                assert!((hit.matched && (out).contains("foo")));
            }
        }
    };
    Ok(())
}

// apps/bgrep/parallel_tests.blood:3873
/// stream_walked_huge_sorted handles size == 0 pre-read raw prefixes with binary and encoding parity
#[test]
fn test_parallel_tests_3873() -> Result<(), TestError> {
    if (std_os_windows() || (std_os_target_os() == 3u8)) {
        return Ok(());
    };
    {
        let _layers = layer("std.os.Libc,std.sys.SystemStdio,std.tasks.Tasks.Deterministic");
        {
            let (m1, l1, o1, _p1) = (run_stream_huge_zero(
                b"foo\x00bar\n",
                &(vec!["--no-line-number".to_owned(), "foo".to_owned()]),
                1_048_576usize,
                false,
            ))?;
            assert!(((!(m1) && (l1 == 0usize)) && (o1 == "")));
            let (m2, _l2, o2, _p2) = (run_stream_huge_zero(
                b"foo\n\x00bar\n",
                &(vec!["--no-line-number".to_owned(), "foo".to_owned()]),
                1_048_576usize,
                false,
            ))?;
            assert!(
                (((m2 && (o2).contains("foo")) && (o2).contains("binary"))
                    && !((o2).contains("bar")))
            );
            let mut u16_foo: &[u8] = &([
                0xFFu8, 0xFEu8, 0x66u8, 0u8, 0x6Fu8, 0u8, 0x6Fu8, 0u8, 0x0Au8, 0u8,
            ]);
            let (m3, _l3, o3, _p3) = (run_stream_huge_zero(
                u16_foo,
                &(vec!["--no-line-number".to_owned(), "foo".to_owned()]),
                1_048_576usize,
                false,
            ))?;
            assert!((m3 && (o3).contains("foo")));
            let mut u16_multi: &[u8] = &([
                0xFFu8, 0xFEu8, 0x66u8, 0u8, 0x6Fu8, 0u8, 0x6Fu8, 0u8, 0x0Au8, 0u8, 0x62u8, 0u8,
                0x61u8, 0u8, 0x72u8, 0u8, 0x0Au8, 0u8,
            ]);
            let (m4, _l4, o4, _p4) = (run_stream_huge_zero(
                u16_multi,
                &(vec![
                    "-U".to_owned(),
                    "--no-line-number".to_owned(),
                    "foo\nbar".to_owned(),
                ]),
                1_048_576usize,
                false,
            ))?;
            assert!(((m4 && (o4).contains("foo")) && (o4).contains("bar")));
        }
    };
    Ok(())
}

// apps/bgrep/parallel_tests.blood:3895
/// try_inline_batch and search_sorted_batch never close and requeue size == 0 FIFOs
#[test]
fn test_parallel_tests_3895() -> Result<(), TestError> {
    if (std_os_windows() || (std_os_target_os() == 3u8)) {
        return Ok(());
    };
    {
        let _layers = layer(
            "std.sys.SystemFs,std.sys.SystemProcess,std.os.Libc,std.sys.SystemStdio,std.tasks.Tasks.Deterministic",
        );
        {
            let mut root: String =
                (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_fifo_sorted".to_owned()))?;
            defer!(t_cleanup(&(root)));
            let mut fifo_data: Bytes = Vec::<u8>::with_capacity(85_000usize);
            let mut i: usize = 0;
            while (i < 80_000usize) {
                (fifo_data).push(b'x');
                if ((i % 63usize) == 62usize) {
                    (fifo_data).push(b'\n');
                };
                i = (i + 1);
            }
            (fifo_data).extend_from_slice(b"\nneedle\ntail\n");
            (std_sys_Fs_write(
                &(std_path_join(&(root), "a.src")),
                &((fifo_data).into_vec()),
            ))?;
            (std_sys_Fs_write(
                &(std_path_join(&(root), "z.txt")),
                &(("after\n").as_bytes().to_vec()),
            ))?;
            (par_spawn_fifo_writer(&(root), "a.fifo", "a.src"))?;
            let mut res_opt: InlineBatch = (run_try_inline_batch_once(
                &(root),
                "a.fifo",
                "z.txt",
                &([std_sys_FileKind::Other, std_sys_FileKind::File]),
                &(vec!["--no-line-number".to_owned(), "needle|after".to_owned()]),
                1usize,
            ))?;
            match res_opt.clone() {
                InlineBatch::Partial {
                    res: res,
                    next_idx: next_idx,
                } => {
                    assert!((next_idx == 1usize));
                    assert!(res.matched);
                    let mut out_s: String =
                        String::from_utf8_lossy(&((res.out).as_slice())).into_owned();
                    assert!(((out_s).contains("needle") && !((out_s).contains("after"))));
                }
                InlineBatch::Done { .. } => {
                    assert!(false)
                }
                InlineBatch::Bail => {
                    assert!(false)
                }
            };
            (par_spawn_fifo_writer(&(root), "a2.fifo", "a.src"))?;
            let mut res2: InlineBatch = (run_try_inline_batch_once(
                &(root),
                "a2.fifo",
                "z.txt",
                &([std_sys_FileKind::Other, std_sys_FileKind::File]),
                &(vec!["--no-line-number".to_owned(), "needle|after".to_owned()]),
                1_048_576usize,
            ))?;
            match res2.clone() {
                InlineBatch::Done { res: res } => {
                    assert!(res.matched);
                    let mut out_s2: String =
                        String::from_utf8_lossy(&((res.out).as_slice())).into_owned();
                    assert!(((out_s2).contains("needle") && (out_s2).contains("after")));
                }
                InlineBatch::Bail => {
                    assert!(false)
                }
                InlineBatch::Partial { .. } => {
                    assert!(false)
                }
            };
            let mut fifo2: Bytes = Vec::<u8>::with_capacity(85_000usize);
            let mut j: usize = 0;
            while (j < 80_000usize) {
                (fifo2).push(b'y');
                if ((j % 63usize) == 62usize) {
                    (fifo2).push(b'\n');
                };
                j = (j + 1);
            }
            (fifo2).extend_from_slice(b"\nneedle\n");
            (std_sys_Fs_write(&(std_path_join(&(root), "b.src")), &((fifo2).into_vec())))?;
            (std_sys_Fs_write(
                &(std_path_join(&(root), "a.txt")),
                &(("before\n").as_bytes().to_vec()),
            ))?;
            (par_spawn_fifo_writer(&(root), "b.fifo", "b.src"))?;
            let (m, had_err, rem, out) = (run_sorted_files_once(
                &(root),
                "",
                &(["a.txt".to_owned(), "b.fifo".to_owned()]),
                &([std_sys_FileKind::File, std_sys_FileKind::Other]),
                &([
                    "--no-line-number".to_owned(),
                    "before|needle".to_owned(),
                    "--sort=path".to_owned(),
                ]),
            ))?;
            assert!(
                ((((m && !(had_err)) && (rem == 0usize)) && (out).contains("before"))
                    && (out).contains("needle"))
            );
        }
    };
    Ok(())
}

// apps/bgrep/parallel_tests.blood:3955
pub fn bom_fifo_source(mut needle: &[u8]) -> Vec<u8> {
    let mut raw: Bytes = Vec::<u8>::with_capacity(85_000usize);
    (raw).push(0xEFu8);
    (raw).push(0xBBu8);
    (raw).push(0xBFu8);
    let mut i: usize = 0;
    while (i < 80_000usize) {
        (raw).push(b'x');
        if ((i % 63usize) == 62usize) {
            (raw).push(b'\n');
        };
        i += 1;
    }
    (raw).extend_from_slice(b"\n");
    (raw).extend_from_slice(needle);
    (raw).extend_from_slice(b"\n");
    (raw).into_vec()
}

// apps/bgrep/parallel_tests.blood:3972
/// par_walked_step and try_inline_batch keep one-shot UTF-8 BOM FIFOs inline
#[test]
fn test_parallel_tests_3972() -> Result<(), TestError> {
    if (std_os_windows() || (std_os_target_os() == 3u8)) {
        return Ok(());
    };
    {
        let _layers = layer(
            "std.sys.SystemFs,std.sys.SystemProcess,std.os.Libc,std.sys.SystemStdio,std.tasks.Tasks.Deterministic",
        );
        {
            let mut root: String =
                (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_bom_fifo".to_owned()))?;
            defer!(t_cleanup(&(root)));
            (std_sys_Fs_write(
                &(std_path_join(&(root), "c.src")),
                &(bom_fifo_source(b"bom_needle")),
            ))?;
            (par_spawn_fifo_writer(&(root), "c.fifo", "c.src"))?;
            let mut opts: Options =
                (argv_opts(&(["--no-line-number".to_owned(), "bom_needle".to_owned()])))?;
            let mut engine: Engine = (Engine_new(&(opts)))?;
            let mut shape: Shape = file_shape(&(opts));
            let mut fcfg: WalkFileCfg = WalkFileCfg {
                color: false,
                shape: shape,
                early_64k: is_early_stream(&(opts), shape),
                sink_mode: SinkMode::Buffer,
                expect_reg: false,
                trust_short: false,
                allow_mmap: false,
            };
            let mut dir: std_os_DirFd = (std_os_DirFd_open_dir_bytes(root.to_owned()))?;
            defer!(std_os_DirFd_close_quiet(dir.clone()));
            let mut nm: String = "c.fifo".to_owned();
            let mut names: Bytes = Vec::<u8>::with_capacity((nm.len() + 1usize));
            (names).extend_from_slice((nm).as_bytes());
            (names).push(0u8);
            let mut shown_buf: Bytes = Vec::<u8>::with_capacity(nm.len());
            (shown_buf).extend_from_slice((nm).as_bytes());
            let mut scratch: Bytes = Vec::<u8>::new();
            let mut out: Bytes = Vec::<u8>::new();
            let mut ctx: Ctx = Ctx_new(0, 0);
            let mut log: FragmentLog = FragmentLog {
                rows: Vec::<u8>::new(),
                dir_rows: Vec::<u8>::new(),
                dirty: false,
            };
            let mut nr: bool = false;
            let mut step: WalkFileStep = par_walked_step_in(
                &(dir),
                &(names),
                0usize,
                nm.len(),
                &mut (shown_buf),
                &(opts),
                &(engine),
                fcfg,
                true,
                b"",
                &mut (scratch),
                &mut (out),
                &mut (ctx),
                &mut (log),
                &mut (nr),
            );
            let mut res: Result<FileHit, i32> = unwrap_walk_done(step.clone());
            assert!(nr);
            match res.clone() {
                Ok(hit) => {
                    assert!(hit.matched);
                }
                Err(_) => {
                    assert!(false);
                }
            };
            let mut out_s: String = String::from_utf8_lossy(&((out).as_slice())).into_owned();
            assert!((out_s).contains("bom_needle"));
            (std_sys_Fs_write(
                &(std_path_join(&(root), "d.src")),
                &(bom_fifo_source(b"bom_needle")),
            ))?;
            (std_sys_Fs_write(
                &(std_path_join(&(root), "z.txt")),
                &(("after\n").as_bytes().to_vec()),
            ))?;
            (par_spawn_fifo_writer(&(root), "d.fifo", "d.src"))?;
            let mut res_opt: InlineBatch = (run_try_inline_batch_once(
                &(root),
                "d.fifo",
                "z.txt",
                &([std_sys_FileKind::File, std_sys_FileKind::File]),
                &(vec!["--no-line-number".to_owned(), "bom_needle|after".to_owned()]),
                1usize,
            ))?;
            match res_opt.clone() {
                InlineBatch::Partial {
                    res: res,
                    next_idx: next_idx,
                } => {
                    assert!((next_idx == 1usize));
                    assert!(res.matched);
                    let mut out_s2: String =
                        String::from_utf8_lossy(&((res.out).as_slice())).into_owned();
                    assert!(((out_s2).contains("bom_needle") && !((out_s2).contains("after"))));
                }
                InlineBatch::Done { .. } => {
                    assert!(false)
                }
                InlineBatch::Bail => {
                    assert!(false)
                }
            };
            (std_sys_Fs_write(
                &(std_path_join(&(root), "e.src")),
                &(bom_fifo_source(b"bom_needle")),
            ))?;
            (std_sys_Fs_write(
                &(std_path_join(&(root), "z.txt")),
                &(("after\n").as_bytes().to_vec()),
            ))?;
            (par_spawn_fifo_writer(&(root), "e.fifo", "e.src"))?;
            let mut res_nd: InlineBatch = (run_try_inline_batch_once(
                &(root),
                "e.fifo",
                "z.txt",
                &([std_sys_FileKind::File, std_sys_FileKind::File]),
                &(vec![
                    "--no-line-number".to_owned(),
                    "--stats".to_owned(),
                    "bom_needle|after".to_owned(),
                ]),
                1usize,
            ))?;
            match res_nd.clone() {
                InlineBatch::Bail => (),
                InlineBatch::Done { .. } => {
                    assert!(false)
                }
                InlineBatch::Partial { .. } => {
                    assert!(false)
                }
            };
            let mut eopts: Options = (argv_opts(
                &([
                    "--no-line-number".to_owned(),
                    "--stats".to_owned(),
                    "bom_needle".to_owned(),
                ]),
            ))?;
            let mut eengine: Engine = (Engine_new(&(eopts)))?;
            let mut eshape: Shape = file_shape(&(eopts));
            let mut efcfg: WalkFileCfg = WalkFileCfg {
                color: false,
                shape: eshape,
                early_64k: is_early_stream(&(eopts), eshape),
                sink_mode: SinkMode::Buffer,
                expect_reg: false,
                trust_short: false,
                allow_mmap: false,
            };
            let mut enm: String = "e.fifo".to_owned();
            let mut enames: Bytes = Vec::<u8>::with_capacity((enm.len() + 1usize));
            (enames).extend_from_slice((enm).as_bytes());
            (enames).push(0u8);
            let mut eshown_buf: Bytes = Vec::<u8>::with_capacity(enm.len());
            (eshown_buf).extend_from_slice((enm).as_bytes());
            let mut escratch: Bytes = Vec::<u8>::new();
            let mut eout: Bytes = Vec::<u8>::new();
            let mut ectx: Ctx = Ctx_new(0, 0);
            let mut elog: FragmentLog = FragmentLog {
                rows: Vec::<u8>::new(),
                dir_rows: Vec::<u8>::new(),
                dirty: false,
            };
            let mut enr: bool = false;
            let mut estep: WalkFileStep = par_walked_step_in(
                &(dir),
                &(enames),
                0usize,
                enm.len(),
                &mut (eshown_buf),
                &(eopts),
                &(eengine),
                efcfg,
                true,
                b"",
                &mut (escratch),
                &mut (eout),
                &mut (ectx),
                &mut (elog),
                &mut (enr),
            );
            let mut eres: Result<FileHit, i32> = unwrap_walk_done(estep.clone());
            assert!(enr);
            match eres.clone() {
                Ok(hit) => {
                    assert!(hit.matched);
                }
                Err(_) => {
                    assert!(false);
                }
            };
            let mut eout_s: String = String::from_utf8_lossy(&((eout).as_slice())).into_owned();
            assert!((eout_s).contains("bom_needle"));
        }
    };
    Ok(())
}

// apps/bgrep/parallel_tests.blood:4070
/// try_inline_batch preserves UTF-16LE prefix and splits huge regular file into queued tail
#[test]
fn test_parallel_tests_4070() -> Result<(), TestError> {
    {
        let _layers = layer("std.sys.SystemFs,std.os.Libc,std.tasks.Tasks.Deterministic");
        {
            let mut root: String =
                (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_inline_tail".to_owned()))?;
            defer!(t_cleanup(&(root)));
            let mut raw: Bytes = Vec::<u8>::with_capacity(640_000usize);
            (raw).push(0xFFu8);
            (raw).push(0xFEu8);
            let mut i: usize = 0;
            while (i < 310_000usize) {
                (raw).push(b'a');
                (raw).push(0u8);
                if ((i % 63usize) == 62usize) {
                    (raw).push(b'\n');
                    (raw).push(0u8);
                };
                i += 1usize;
            }
            (raw).push(b'\n');
            (raw).push(0u8);
            (std_sys_Fs_write(&(std_path_join(&(root), "a_u16.txt")), &((raw).into_vec())))?;
            let mut huge: Bytes = Vec::<u8>::with_capacity(320_000usize);
            let mut h: usize = 0;
            while (h < 26_000usize) {
                (huge).extend_from_slice(b"huge_needle\n");
                h += 1usize;
            }
            (std_sys_Fs_write(
                &(std_path_join(&(root), "b_huge.txt")),
                &((huge).into_vec()),
            ))?;
            let mut ib0: InlineBatch = (run_try_inline_batch_once(
                &(root),
                "a_u16.txt",
                "b_huge.txt",
                &([std_sys_FileKind::File, std_sys_FileKind::File]),
                &(vec!["--no-line-number".to_owned(), "huge_needle".to_owned()]),
                1_048_576usize,
            ))?;
            match ib0.clone() {
                InlineBatch::Partial {
                    res: res,
                    next_idx: next_idx,
                } => {
                    assert!((next_idx == 1usize));
                    assert!(!(res.matched));
                    assert!(((res.out).len() == 0usize));
                }
                InlineBatch::Done { .. } => {
                    assert!(false)
                }
                InlineBatch::Bail => {
                    assert!(false)
                }
            };
            let mut hit: Bytes = Vec::<u8>::with_capacity(640_016usize);
            (hit).push(0xFFu8);
            (hit).push(0xFEu8);
            let mut j: usize = 0;
            while (j < 310_000usize) {
                (hit).push(b'a');
                (hit).push(0u8);
                if ((j % 63usize) == 62usize) {
                    (hit).push(b'\n');
                    (hit).push(0u8);
                };
                j += 1usize;
            }
            (hit).push(b'\n');
            (hit).push(0u8);
            (hit).extend_from_slice(b"b\x00o\x00m\x00_\x00h\x00i\x00t\x00\n\x00");
            (std_sys_Fs_write(&(std_path_join(&(root), "a_u16.txt")), &((hit).into_vec())))?;
            let mut ib1: InlineBatch = (run_try_inline_batch_once(
                &(root),
                "a_u16.txt",
                "b_huge.txt",
                &([std_sys_FileKind::File, std_sys_FileKind::File]),
                &(vec![
                    "--no-line-number".to_owned(),
                    "bom_hit|huge_needle".to_owned(),
                ]),
                1_048_576usize,
            ))?;
            match ib1.clone() {
                InlineBatch::Partial {
                    res: res,
                    next_idx: next_idx,
                } => {
                    assert!((next_idx == 1usize));
                    assert!(res.matched);
                    let mut out_s: String =
                        String::from_utf8_lossy(&((res.out).as_slice())).into_owned();
                    assert!(((out_s).contains("bom_hit") && !((out_s).contains("huge_needle"))));
                }
                InlineBatch::Done { .. } => {
                    assert!(false)
                }
                InlineBatch::Bail => {
                    assert!(false)
                }
            };
            let mut split_subs: Vec<PendingChildDir> = vec![];
            (split_subs).push(PendingChildDir {
                rel: Vec::<u8>::new(),
                path_cstr: Vec::<u8>::new(),
                rel_off: 0u32,
                order_pos: 0u32,
            });
            (split_subs).push(PendingChildDir {
                rel: Vec::<u8>::new(),
                path_cstr: Vec::<u8>::new(),
                rel_off: 0u32,
                order_pos: 2u32,
            });
            let mut b0_names: Bytes = Vec::<u8>::new();
            (b0_names).extend_from_slice(b"aa");
            (b0_names).push(0u8);
            (b0_names).extend_from_slice(b"bb");
            (b0_names).push(0u8);
            (b0_names).extend_from_slice(b"cc");
            (b0_names).push(0u8);
            let mut s0: walk_RawDirItem = walk_RawDirItem {
                off: 0u32,
                len: 2u32,
                kind: std_sys_FileKind::File,
                hidden: false,
                ino: 0usize,
                meta: BulkMeta {
                    present: false,
                    size: 0,
                    disk: 0,
                    mtime_ns: 0,
                    mode: 0,
                },
            };
            let mut s1: walk_RawDirItem = walk_RawDirItem {
                off: 3u32,
                len: 2u32,
                kind: std_sys_FileKind::File,
                hidden: false,
                ino: 0usize,
                meta: BulkMeta {
                    present: false,
                    size: 0,
                    disk: 0,
                    mtime_ns: 0,
                    mode: 0,
                },
            };
            let mut s2: walk_RawDirItem = walk_RawDirItem {
                off: 6u32,
                len: 2u32,
                kind: std_sys_FileKind::File,
                hidden: false,
                ino: 0usize,
                meta: BulkMeta {
                    present: false,
                    size: 0,
                    disk: 0,
                    mtime_ns: 0,
                    mode: 0,
                },
            };
            let mut b0_spans: Vec<walk_RawDirItem> = vec![s0, s1, s2];
            let mut split_batches: Vec<FileBatch> = vec![];
            (split_batches).push(FileBatch {
                names: b0_names.clone(),
                spans: b0_spans.clone(),
                order_pos: 1u32,
            });
            (split_batches).push(FileBatch {
                names: Vec::<u8>::new(),
                spans: vec![],
                order_pos: 3u32,
            });
            let (new_batches, new_steps) =
                split_inline_batch_head(&mut (split_subs), split_batches.clone(), 4u32, 1usize);
            assert!((new_steps == 5u32));
            assert!(((new_batches).len() == 3usize));
            assert!((((new_batches)[0]).order_pos == 1u32));
            assert!(((((new_batches)[0]).spans).len() == 0usize));
            assert!((((new_batches)[1]).order_pos == 2u32));
            assert!(((((new_batches)[1]).spans).len() == 2usize));
            assert!(
                ((((((new_batches)[1]).spans)[0]).off == 3u32)
                    && (((((new_batches)[1]).spans)[0]).len == 2u32))
            );
            assert!(
                ((((((new_batches)[1]).spans)[1]).off == 6u32)
                    && (((((new_batches)[1]).spans)[1]).len == 2u32))
            );
            assert!(std_bytes_eq(
                &((((new_batches)[1]).names).as_slice()),
                b"aa\x00bb\x00cc\x00"
            ));
            assert!((((new_batches)[2]).order_pos == 4u32));
            assert!((((split_subs)[0]).order_pos == 0u32));
            assert!((((split_subs)[1]).order_pos == 3u32));
        }
    };
    Ok(())
}

// apps/bgrep/parallel_tests.blood:4180
/// stream_walked_huge_sorted flushes bounded chunks and stops on cancellation for size == 0
#[test]
fn test_parallel_tests_4180() -> Result<(), TestError> {
    if (std_os_windows() || (std_os_target_os() == 3u8)) {
        return Ok(());
    };
    {
        let _layers =
            layer("std.sys.SystemFs,std.os.Libc,std.sys.SystemStdio,std.tasks.Tasks.Deterministic");
        {
            let (mf, lf, of, pf) = (run_stream_huge_zero(
                b"alpha\nbeta\n",
                &(vec!["--no-line-number".to_owned(), "alpha|beta".to_owned()]),
                8usize,
                false,
            ))?;
            assert!(
                ((((mf && (lf == 0usize)) && (of == "")) && (pf).contains("alpha"))
                    && (pf).contains("beta"))
            );
            let (mc, lc, oc, pc) = (run_stream_huge_zero(
                b"alpha\n",
                &(vec!["--no-line-number".to_owned(), "alpha".to_owned()]),
                1_048_576usize,
                true,
            ))?;
            assert!((((!(mc) && (lc == 0usize)) && (oc == "")) && (pc == "")));
            let (mh, lh, oh, ph) = (run_stream_huge_zero(
                b"foo\n\x00bar\n",
                &(vec!["--no-line-number".to_owned(), "foo".to_owned()]),
                1_048_576usize,
                true,
            ))?;
            assert!((((!(mh) && (lh == 0usize)) && (oh == "")) && (ph == "")));
            let (mb, lb, ob, pb) = (run_stream_huge_zero(
                b"foo\n\x00bar\n",
                &(vec![
                    "--no-line-number".to_owned(),
                    "--binary".to_owned(),
                    "foo".to_owned(),
                ]),
                1_048_576usize,
                true,
            ))?;
            assert!((((!(mb) && (lb == 0usize)) && (ob == "")) && (pb == "")));
            let (mu, lu, ou, pu) = (run_stream_huge_zero(
                b"alpha\n",
                &(vec![
                    "--no-line-number".to_owned(),
                    "-U".to_owned(),
                    "alpha".to_owned(),
                ]),
                1_048_576usize,
                true,
            ))?;
            assert!((((!(mu) && (lu == 0usize)) && (ou == "")) && (pu == "")));
            let mut root: String =
                (std_os_temp_dir("/tmp".to_owned(), "b2_bgrep_stream_nul".to_owned()))?;
            defer!(t_cleanup(&(root)));
            let mut nul_path: String = std_path_join(&(root), "nul.bin");
            let mut nraw: Bytes = Vec::<u8>::with_capacity(145_600usize);
            (nraw).extend_from_slice(b"\nneedle\n");
            let mut xni: usize = 0;
            while (xni < 65_500usize) {
                (nraw).push(b'x');
                xni += 1;
            }
            (nraw).push(0u8);
            (nraw).extend_from_slice(b"tail\n");
            let mut yni: usize = 0;
            while (yni < 80_000usize) {
                (nraw).push(b'y');
                yni += 1;
            }
            (std_sys_Fs_write(&(nul_path), &((nraw).into_vec())))?;
            let mut nopts: Options =
                (argv_opts(&(["--no-line-number".to_owned(), "needle".to_owned()])))?;
            let mut nengine: Engine = (Engine_new(&(nopts)))?;
            let mut nrun: SortedRun = SortedRun {
                shown_prefix: Vec::<u8>::new(),
                glob_prefix: Vec::<u8>::new(),
                opts: nopts.clone(),
                engine: nengine.clone(),
            };
            let mut ncfg: WalkRunCfg = WalkRunCfg {
                color: false,
                sink_mode: SinkMode::Buffer,
                caps: ReorderCaps {
                    soft_cap: 65536usize,
                    hard_cap: 131072usize,
                    flush_bytes: 65536usize,
                },
                sub_batch_cap: 1_048_576usize,
                unit_reserve: 64usize,
                max_free_bufs: 1usize,
            };
            let mut nslot: DirSlot = new_dir_slot(0u32, 0u32, 0usize, ROOT_DFS_HI);
            nslot.listed = true;
            nslot.plan = vec![PlanStep::Files { batch_idx: 0u32 }];
            nslot.batches = vec![None];
            nslot.batch_done = vec![false];
            let mut ninit_st: WalkState = WalkState {
                dirs: vec![nslot.clone()],
                dig_bank: walk_DigBank_new(),
                work_heap: vec![],
                frontier: vec![FrontierFrame {
                    dir_id: 0u32,
                    step_idx: 0u32,
                }],
                coalesce_out: Vec::<u8>::new(),
                spare_out: Vec::<u8>::new(),
                free_bufs: vec![],
                coalesce_err: vec![],
                in_flight_reserved: 64usize,
                pending_units: 1usize,
                buffered_bytes: 0,
                active_flush_bytes: 0,
                peak_buffered_bytes: 0,
                parked_waiters: 0,
                flushing: false,
                printed_any: false,
                totals: Totals {
                    searches: 0,
                    matched_files: 0,
                    bytes: 0,
                    lines: 0,
                    matches: 0,
                    bytes_printed: 0,
                    elapsed_ns: 0,
                },
                matched: false,
                had_error: false,
                epipe: false,
                write_errno: 0,
                flushes_done: 0,
                heap_scan_queue: vec![],
            };
            let mut nfd: std_os_Fd = (std_os_open(nul_path.to_owned(), sys::O_RDONLY, 0u32))?;
            let mut npool: SortedPool = SortedPool {
                mutex: std_sync_Mutex_new(ninit_st.clone()),
                wake: std_sync_Channel_unbounded(),
                captured: std_sync_Mutex_new(Vec::<u8>::new()),
                cfg: ncfg,
            };
            let mut nscratch: Bytes = Vec::<u8>::with_capacity(262_144usize);
            let mut ali: usize = 0;
            while (ali < 1086usize) {
                let mut aci: usize = 0;
                while (aci < 63usize) {
                    (nscratch).push(b'a');
                    aci += 1;
                }
                (nscratch).push(b'\n');
                ali += 1;
            }
            let mut aei: usize = 0;
            while (aei < 28usize) {
                (nscratch).push(b'a');
                aei += 1;
            }
            (nscratch).push(b'\n');
            (nscratch).extend_from_slice(b"xxx");
            let mut nw: SortedWorker = SortedWorker {
                list: SortedListBufs {
                    dent: Vec::<u8>::new(),
                    names: Vec::<u8>::new(),
                    spans: vec![],
                },
                scratch: nscratch.clone(),
                ctx: Ctx_new(0usize, 0usize),
                log: FragmentLog {
                    rows: Vec::<u8>::new(),
                    dir_rows: Vec::<u8>::new(),
                    dirty: false,
                },
            };
            let mut nout: Bytes = Vec::<u8>::new();
            let mut nprog: SortedStreamProg = SortedStreamProg {
                first_seen: false,
                starts_sep: false,
            };
            let mut nmatched: bool = false;
            let mut nout_len: usize = 0usize;
            let mut nout_s: String = "".to_owned();
            let mut nerr_code: i32 = 0;
            let mut npub_s: String = "".to_owned();
            std::thread::scope(|scope| {
                let mut tok: std_tasks_CancelToken = std_tasks_scope_token();
                let mut res: Result<FileHit, i32> = match (|| -> Result<_, Many> {
                    Ok({
                        Ok((stream_walked_huge_sorted(
                            b"zero",
                            SortedHugeJob {
                                fd: nfd.clone(),
                                size: 0usize,
                                dir_id: 0u32,
                                batch_idx: 0u32,
                            },
                            &(nrun),
                            &(npool),
                            &(tok),
                            &mut (nw),
                            &mut (nout),
                            &mut (nprog),
                            false,
                        ))?)
                    })
                })() {
                    Ok(value) => value,
                    Err(Many::Errno(Errno { code: code })) => Err(code),
                    Err(Many::NotFound(NotFound {})) => Err(sys::EINVAL),
                    Err(e) => unreachable!("{e:?}"),
                };
                match res.clone() {
                    Ok(hit) => {
                        nmatched = hit.matched;
                        nout_len = (nout).len();
                        nout_s = String::from_utf8_lossy(&((nout).as_slice())).into_owned();
                    }
                    Err(code) => {
                        nerr_code = code;
                    }
                };
            });
            let SortedPool {
                mutex: nwm,
                wake: nwc,
                captured: ncap,
                cfg: _nc,
            } = npool.clone();
            (nwc).close();
            let _ = std_sync_Channel_into_vec(nwc.clone());
            let mut ncap_bytes: Bytes = std_sync_Mutex_into_inner(ncap.clone());
            let mut nfinal_st: WalkState = std_sync_Mutex_into_inner(nwm.clone());
            drain_frontier_into_coalesce(
                &mut (nfinal_st),
                &(nopts),
                usize::MAX,
                ncfg.max_free_bufs,
            );
            for msg in (nfinal_st.coalesce_err).iter().cloned() {
                std_sys_Stdio_eprintln(msg.to_owned());
            }
            (ncap_bytes).extend_from_slice(&((nfinal_st.coalesce_out).as_slice()));
            npub_s = String::from_utf8_lossy(&((ncap_bytes).as_slice())).into_owned();
            assert!((nerr_code == 0));
            assert!((((!(nmatched) && (nout_len == 0usize)) && (nout_s == "")) && (npub_s == "")));
            let mut cap_path: String = std_path_join(&(root), "cap.bin");
            let mut craw: Bytes = Vec::<u8>::with_capacity(100_000usize);
            let mut cri: usize = 0;
            while (cri < 100_000usize) {
                (craw).push(b'z');
                cri += 1;
            }
            (std_sys_Fs_write(&(cap_path), &((craw).into_vec())))?;
            let mut cfd: std_os_Fd = (std_os_open(cap_path.to_owned(), sys::O_RDONLY, 0u32))?;
            defer!(std_os_close_quiet(cfd.clone()));
            let mut cbuf: Bytes = Vec::<u8>::with_capacity(262_144usize);
            (cbuf).extend_from_slice(b"xxx");
            let mut cgot: usize = (read_stream_step(&(cfd), &mut (cbuf), READ_BLOCK))?;
            assert!(
                (((cgot > 0usize) && (cgot <= READ_BLOCK)) && ((cbuf).len() == (3usize + cgot)))
            );
        }
    };
    Ok(())
}
