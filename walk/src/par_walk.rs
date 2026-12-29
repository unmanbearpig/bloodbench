// Ported from pkg/walk/par_walk.blood (Blood 0.0.19, MIT, Anomaly).
// pkg/walk/par_walk.blood:10
pub const MAX_WORKERS: usize = 32usize;

// pkg/walk/par_walk.blood:14
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct FdPlan {
    pub workers: usize,
    pub pin_budget: u32,
}

// pkg/walk/par_walk.blood:23
pub fn compute_fd_plan_for_reserved(
    mut requested: usize,
    mut cpu_count: usize,
    mut nofile_soft: usize,
    mut reserve: usize,
) -> FdPlan {
    let mut raw: usize = if (requested == 0usize) {
        cpu_count
    } else {
        requested
    };
    let mut base_w: usize = if (raw < 1usize) {
        1usize
    } else if (raw > MAX_WORKERS) {
        MAX_WORKERS
    } else {
        raw
    };
    let mut avail: usize = if (nofile_soft > reserve) {
        (nofile_soft - reserve)
    } else {
        2usize
    };
    let mut max_w: usize = if (avail >= 2usize) {
        (avail / 2usize)
    } else {
        1usize
    };
    let mut workers: usize = if (base_w < max_w) { base_w } else { max_w };
    let mut active_need: usize = ((workers * 2usize) + 2usize);
    let mut raw_total: usize = if (avail > active_need) {
        (avail - active_need)
    } else {
        0usize
    };
    let mut cap_ceil: usize = if ((workers * 4usize) > 40usize) {
        (workers * 4usize)
    } else {
        40usize
    };
    let mut inline_cap: usize = if (raw_total > cap_ceil) {
        cap_ceil
    } else {
        raw_total
    };
    FdPlan {
        workers: workers,
        pin_budget: ((inline_cap / workers) as u32),
    }
}

// pkg/walk/par_walk.blood:38
pub fn compute_fd_plan_for(
    mut requested: usize,
    mut cpu_count: usize,
    mut nofile_soft: usize,
) -> FdPlan {
    compute_fd_plan_for_reserved(requested, cpu_count, nofile_soft, 4usize)
}

// pkg/walk/par_walk.blood:43
pub fn compute_fd_plan_reserved(mut requested: usize, mut reserve: usize) -> FdPlan {
    compute_fd_plan_for_reserved(
        requested,
        std_os_cpu_count(),
        std_os_nofile_soft_limit(),
        reserve,
    )
}

// pkg/walk/par_walk.blood:48
pub fn compute_fd_plan(mut requested: usize) -> FdPlan {
    compute_fd_plan_reserved(requested, 4usize)
}

// pkg/walk/par_walk.blood:57
#[derive(Clone, Debug, PartialEq)]
pub struct DirJob {
    pub ticket: u32,
    pub parent_ticket: u32,
    pub entry_ord: u32,
    pub depth: u32,
    pub parent_pin: Option<std_os_DirPin>,
    pub known_dev: usize,
    pub pre_own_dsize: usize,
    pub path_cstr: Bytes,
    pub leaf_off: u32,
    pub rel_off: u32,
    pub need_own_stat: bool,
    pub follow_self: bool,
    pub known_ino: usize,
    pub ancestors: Vec<usize>,
}

// pkg/walk/par_walk.blood:79
pub fn DirJob_root(
    mut open_path: &str,
    mut known_dev: usize,
    mut pre_own_dsize: usize,
    mut follow_self: bool,
) -> DirJob {
    let mut pc: Bytes = Vec::<u8>::with_capacity(((*open_path).len() + 1usize));
    (pc).extend_from_slice((open_path).as_bytes());
    (pc).push(0u8);
    let mut end: u32 = ((*open_path).len() as u32);
    DirJob {
        ticket: 0u32,
        parent_ticket: 0u32,
        entry_ord: 0u32,
        depth: 0u32,
        parent_pin: None,
        known_dev: known_dev,
        pre_own_dsize: pre_own_dsize,
        path_cstr: pc.clone(),
        leaf_off: end,
        rel_off: end,
        need_own_stat: false,
        follow_self: follow_self,
        known_ino: 0usize,
        ancestors: vec![],
    }
}

// pkg/walk/par_walk.blood:94
#[inline]
pub fn DirJob_full_len(mut j: &DirJob) -> usize {
    if (((*j).path_cstr).len() > 0usize) {
        (((*j).path_cstr).len() - 1usize)
    } else {
        0usize
    }
}

// pkg/walk/par_walk.blood:100
#[inline]
pub fn DirJob_leaf_len(mut j: &DirJob) -> usize {
    let mut end: usize = DirJob_full_len(&(*j));
    let mut lo: usize = ((*j).leaf_off as usize);
    if (end > lo) { (end - lo) } else { 0usize }
}

// pkg/walk/par_walk.blood:108
pub fn DirJob_child_in(
    mut flavor: std_path_PathFlavor,
    mut parent: &DirJob,
    mut ticket: u32,
    mut entry_ord: u32,
    mut raw_leaf: &[u8],
    mut known_dev: usize,
    mut pre_own_dsize: usize,
    mut need_own_stat: bool,
) -> DirJob {
    let mut plen: usize = DirJob_full_len(&(*parent));
    let mut need_sep: bool = if (plen == 0usize) {
        false
    } else if (matches!(flavor, std_path_PathFlavor::Windows))
        && (plen == 2usize)
        && (((*parent).path_cstr).as_bytes()[1usize] == b':')
    {
        false
    } else {
        !(std_path_is_sep_in(flavor, ((*parent).path_cstr).as_bytes()[(plen - 1usize)]))
    };
    let mut sep: u8 = match flavor {
        std_path_PathFlavor::Windows => b'\\',
        std_path_PathFlavor::Posix => b'/',
    };
    let mut cap: usize =
        (((plen + (if need_sep { 1usize } else { 0usize })) + raw_leaf.len()) + 1usize);
    let mut pc: Bytes = Vec::<u8>::with_capacity(cap);
    if (plen > 0usize) {
        (pc).extend_from_slice(&(&((*parent).path_cstr)[0usize..plen]));
    };
    if need_sep {
        (pc).push(sep);
    };
    let mut child_leaf_off: u32 = ((pc).len() as u32);
    (pc).extend_from_slice(raw_leaf);
    (pc).push(0u8);
    let mut child_rel_off: u32 = if ((*parent).depth == 0u32) {
        child_leaf_off
    } else {
        (*parent).rel_off
    };
    DirJob {
        ticket: ticket,
        parent_ticket: (*parent).ticket,
        entry_ord: entry_ord,
        depth: ((*parent).depth + 1u32),
        parent_pin: None,
        known_dev: known_dev,
        pre_own_dsize: pre_own_dsize,
        path_cstr: pc.clone(),
        leaf_off: child_leaf_off,
        rel_off: child_rel_off,
        need_own_stat: need_own_stat,
        follow_self: false,
        ancestors: ((*parent).ancestors).clone(),
        known_ino: 0usize,
    }
}

// pkg/walk/par_walk.blood:141
pub fn DirJob_child(
    mut parent: &DirJob,
    mut ticket: u32,
    mut entry_ord: u32,
    mut raw_leaf: &[u8],
    mut known_dev: usize,
    mut pre_own_dsize: usize,
    mut need_own_stat: bool,
) -> DirJob {
    DirJob_child_in(
        std_path_host_flavor(),
        &(*parent),
        ticket,
        entry_ord,
        raw_leaf,
        known_dev,
        pre_own_dsize,
        need_own_stat,
    )
}

// pkg/walk/par_walk.blood:150
pub fn DirJob_push_ancestor(mut j: &mut DirJob, mut dev: usize, mut ino: usize) -> () {
    ((*j).ancestors).push(dev);
    ((*j).ancestors).push(ino);
}

// pkg/walk/par_walk.blood:157
pub fn DirJob_ancestor_has(mut j: &DirJob, mut dev: usize, mut ino: usize) -> bool {
    let mut n: usize = ((*j).ancestors).len();
    let mut i: usize = 0usize;
    while ((i + 1usize) < n) {
        if (((*j).ancestors)[i] == dev) && (((*j).ancestors)[(i + 1usize)] == ino) {
            return true;
        };
        i += 2usize;
    }
    false
}

// pkg/walk/par_walk.blood:169
#[derive(Clone, Debug, PartialEq)]
pub struct ActiveDirJob {
    pub job: DirJob,
    pub parent_dir: Option<std_os_DirFd>,
}

// pkg/walk/par_walk.blood:176
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct StealConfig {
    pub workers: usize,
    pub deadline_ns: usize,
}

// pkg/walk/par_walk.blood:184
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct StealShared {}

// pkg/walk/par_walk.blood:187
pub fn StealShared_new(
    mut seeds: &mut Vec<DirJob>,
    mut initial_next_ticket: u32,
    mut workers: usize,
    mut deadline_ns: usize,
) -> (
    std_sync_Channel<DirJob>,
    std_sync_Atomic<usize>,
    std_sync_Atomic<u32>,
    std_sync_Atomic<u32>,
    StealConfig,
) {
    let mut seed_count: usize = (*seeds).len();
    let mut work_ch: std_sync_Channel<DirJob> = std_sync_Channel_unbounded();
    while ((*seeds).len() > 0usize) {
        let mut j: DirJob =
            match (|| -> Result<_, NotFound> { Ok({ ((*seeds).pop().ok_or(NotFound {}))? }) })() {
                Ok(value) => value,
                Err(NotFound {}) => break,
            };
        let _ = (work_ch).send(j.clone());
    }
    (
        work_ch.clone(),
        std_sync_Atomic_new(seed_count),
        std_sync_Atomic_new(0u32),
        std_sync_Atomic_new(initial_next_ticket),
        StealConfig {
            workers: workers,
            deadline_ns: deadline_ns,
        },
    )
}

// pkg/walk/par_walk.blood:208
#[inline]
pub fn StealShared_alloc_tickets(
    mut sh: &(
        std_sync_Channel<DirJob>,
        std_sync_Atomic<usize>,
        std_sync_Atomic<u32>,
        std_sync_Atomic<u32>,
        StealConfig,
    ),
    mut count: u32,
) -> u32 {
    ((*sh).3).fetch_add(count, std_sync_Ordering::Relaxed)
}

// pkg/walk/par_walk.blood:216
pub fn StealShared_finish(
    mut sh: (
        std_sync_Channel<DirJob>,
        std_sync_Atomic<usize>,
        std_sync_Atomic<u32>,
        std_sync_Atomic<u32>,
        StealConfig,
    ),
) -> (u32, Vec<DirJob>) {
    let (work_ch, outstanding, idle_workers, next_ticket, _cfg) = sh.clone();
    let mut final_tk: u32 = std_sync_Atomic_into_inner(next_ticket.clone());
    let _ = std_sync_Atomic_into_inner(outstanding.clone());
    let _ = std_sync_Atomic_into_inner(idle_workers.clone());
    let mut rem: Vec<DirJob> = std_sync_Channel_into_vec(work_ch.clone());
    (final_tk, rem.clone())
}

// pkg/walk/par_walk.blood:229
#[derive(Clone, Debug, PartialEq)]
pub struct StealWorker {
    pub pins: std_os_DirPinPool,
    pub pin_budget: u32,
    pub local_stack: Vec<DirJob>,
    pub leftover: Vec<DirJob>,
    pub keep_scratch: Vec<DirJob>,
}

// pkg/walk/par_walk.blood:238
pub fn StealWorker_new(mut pin_budget: u32) -> StealWorker {
    StealWorker {
        pins: std_os_DirPinPool_new(pin_budget),
        pin_budget: pin_budget,
        local_stack: vec![],
        leftover: vec![],
        keep_scratch: vec![],
    }
}

// pkg/walk/par_walk.blood:249
pub fn detach_job_pin(mut job: &mut DirJob, mut pins: &std_os_DirPinPool) -> () {
    if let Some(pin) = ((*job).parent_pin) {
        (*pins).release(pin);
        (*job).parent_pin = None;
    };
}

// pkg/walk/par_walk.blood:256
pub fn unwrap_job_send_err(mut e: std_sync_SendError<DirJob>) -> DirJob {
    match e.clone() {
        std_sync_SendError::Closed { item: item } => item,
        std_sync_SendError::Full { item: item } => item,
    }
}

// pkg/walk/par_walk.blood:260
pub fn send_job_or_leftover(
    mut sh: &(
        std_sync_Channel<DirJob>,
        std_sync_Atomic<usize>,
        std_sync_Atomic<u32>,
        std_sync_Atomic<u32>,
        StealConfig,
    ),
    mut pins: &std_os_DirPinPool,
    mut job_in: DirJob,
    mut leftover: &mut Vec<DirJob>,
) -> () {
    let mut dj: DirJob = job_in.clone();
    detach_job_pin(&mut (dj), &(*pins));
    if let Err(e) = (((*sh).0).send(dj.clone())) {
        dj = unwrap_job_send_err(e);
        detach_job_pin(&mut (dj), &(*pins));
        (*leftover).push(dj.clone());
        let _ = ((*sh).1).fetch_sub(1usize, std_sync_Ordering::AcqRel);
    };
}

// pkg/walk/par_walk.blood:274
pub fn donate_half_from_worker(
    mut sh: &(
        std_sync_Channel<DirJob>,
        std_sync_Atomic<usize>,
        std_sync_Atomic<u32>,
        std_sync_Atomic<u32>,
        StealConfig,
    ),
    mut w: &mut StealWorker,
) -> () {
    let mut n: usize = ((*w).local_stack).len();
    if (((*sh).4.workers <= 1usize) || (n == 0usize)) {
        return ();
    };
    if (((*sh).2).load(std_sync_Ordering::Relaxed) == 0u32) {
        return ();
    };
    let mut give: usize = ((n + 1usize) / 2usize);
    let mut keep_n: usize = (n - give);
    ((*w).keep_scratch).reserve(keep_n);
    for _i in 0..keep_n {
        let mut kj: DirJob = match (|| -> Result<_, NotFound> {
            Ok({ (((*w).local_stack).pop().ok_or(NotFound {}))? })
        })() {
            Ok(value) => value,
            Err(NotFound {}) => break,
        };
        ((*w).keep_scratch).push(kj.clone());
    }
    while (((*w).local_stack).len() > 0usize) {
        let mut dj: DirJob = match (|| -> Result<_, NotFound> {
            Ok({ (((*w).local_stack).pop().ok_or(NotFound {}))? })
        })() {
            Ok(value) => value,
            Err(NotFound {}) => break,
        };
        send_job_or_leftover(&(*sh), &((*w).pins), dj.clone(), &mut ((*w).leftover));
    }
    while (((*w).keep_scratch).len() > 0usize) {
        let mut kj: DirJob = match (|| -> Result<_, NotFound> {
            Ok({ (((*w).keep_scratch).pop().ok_or(NotFound {}))? })
        })() {
            Ok(value) => value,
            Err(NotFound {}) => break,
        };
        ((*w).local_stack).push(kj.clone());
    }
}

// pkg/walk/par_walk.blood:301
pub fn StealWorker_next_job(
    mut w: &mut StealWorker,
    mut sh: &(
        std_sync_Channel<DirJob>,
        std_sync_Atomic<usize>,
        std_sync_Atomic<u32>,
        std_sync_Atomic<u32>,
        StealConfig,
    ),
    mut cur_active: Option<ActiveDirJob>,
    mut before_wait: &dyn Fn(),
) -> Option<ActiveDirJob> {
    if ((*sh).4.deadline_ns != 0usize) && (std_perf_now_ns() >= (*sh).4.deadline_ns) {
        match cur_active.clone() {
            Some(aj) => {
                let ActiveDirJob {
                    job: mut job,
                    parent_dir: parent_dir,
                } = aj.clone();
                match parent_dir.clone() {
                    Some(d) => std_os_DirFd_close_quiet(d.clone()),
                    None => (),
                };
                detach_job_pin(&mut (job), &((*w).pins));
                ((*w).leftover).push(job.clone());
                let _ = ((*sh).1).fetch_sub(1usize, std_sync_Ordering::AcqRel);
            }
            None => (),
        };
        while (((*w).local_stack).len() > 0usize) {
            let mut lj: DirJob = match (|| -> Result<_, NotFound> {
                Ok({ (((*w).local_stack).pop().ok_or(NotFound {}))? })
            })() {
                Ok(value) => value,
                Err(NotFound {}) => break,
            };
            detach_job_pin(&mut (lj), &((*w).pins));
            ((*w).leftover).push(lj.clone());
            let _ = ((*sh).1).fetch_sub(1usize, std_sync_Ordering::AcqRel);
        }
        ((*sh).0).close();
        return None;
    };
    donate_half_from_worker(&(*sh), &mut (*w));
    match cur_active.clone() {
        Some(aj) => return Some(aj.clone()),
        None => (),
    };
    if (((*w).local_stack).len() > 0usize) {
        let mut local_pop: Option<DirJob> = match (|| -> Result<_, NotFound> {
            Ok({ Some((((*w).local_stack).pop().ok_or(NotFound {}))?) })
        })() {
            Ok(value) => value,
            Err(NotFound {}) => None,
        };
        if let Some(lj) = (local_pop.clone()) {
            return Some(ActiveDirJob {
                job: lj.clone(),
                parent_dir: None,
            });
        };
    };
    before_wait();
    if ((*sh).4.workers > 1usize) {
        let _ = ((*sh).2).fetch_add(1u32, std_sync_Ordering::AcqRel);
    };
    let mut recv_res: Option<DirJob> =
        match (|| -> Result<_, ChannelClosed> { Ok({ Some((((*sh).0).recv())?) }) })() {
            Ok(value) => value,
            Err(ChannelClosed {}) => None,
        };
    if ((*sh).4.workers > 1usize) {
        let _ = ((*sh).2).fetch_sub(1u32, std_sync_Ordering::AcqRel);
    };
    match recv_res.clone() {
        Some(j) => Some(ActiveDirJob {
            job: j.clone(),
            parent_dir: None,
        }),
        None => None,
    }
}

// pkg/walk/par_walk.blood:356
pub fn StealWorker_finish_failed_dir(
    mut sh: &(
        std_sync_Channel<DirJob>,
        std_sync_Atomic<usize>,
        std_sync_Atomic<u32>,
        std_sync_Atomic<u32>,
        StealConfig,
    ),
) -> bool {
    if (((*sh).1).fetch_sub(1usize, std_sync_Ordering::AcqRel) == 1usize) {
        ((*sh).0).close();
        true
    } else {
        false
    }
}

// pkg/walk/par_walk.blood:369
pub fn StealWorker_dispatch_children(
    mut w: &mut StealWorker,
    mut sh: &(
        std_sync_Channel<DirJob>,
        std_sync_Atomic<usize>,
        std_sync_Atomic<u32>,
        std_sync_Atomic<u32>,
        StealConfig,
    ),
    mut parent_depth: u32,
    mut dir: std_os_DirFd,
    mut child_jobs: &mut Vec<DirJob>,
) -> (bool, Option<ActiveDirJob>) {
    let mut m: usize = (*child_jobs).len();
    if (m == 0usize) {
        std_os_DirFd_close_quiet(dir.clone());
        return (StealWorker_finish_failed_dir(&(*sh)), None);
    };
    if (m == 1usize) {
        let mut only: DirJob = match (|| -> Result<_, NotFound> {
            Ok({ ((*child_jobs).pop().ok_or(NotFound {}))? })
        })() {
            Ok(value) => value,
            Err(NotFound {}) => {
                std_os_DirFd_close_quiet(dir.clone());
                return (StealWorker_finish_failed_dir(&(*sh)), None);
            }
        };
        return (
            false,
            Some(ActiveDirJob {
                job: only.clone(),
                parent_dir: Some(dir.clone()),
            }),
        );
    };
    let _ = ((*sh).1).fetch_add((m - 1usize), std_sync_Ordering::AcqRel);
    let mut self_job: DirJob =
        match (|| -> Result<_, NotFound> { Ok({ ((*child_jobs).pop().ok_or(NotFound {}))? }) })() {
            Ok(value) => value,
            Err(NotFound {}) => {
                std_os_DirFd_close_quiet(dir.clone());
                return (false, None);
            }
        };
    if ((*sh).4.workers > 1usize) {
        if ((parent_depth == 0u32)
            || ((parent_depth == 1u32) && (((*w).local_stack).len() == 0usize)))
        {
            while ((*child_jobs).len() > 0usize) {
                let mut cj: DirJob = match (|| -> Result<_, NotFound> {
                    Ok({ ((*child_jobs).pop().ok_or(NotFound {}))? })
                })() {
                    Ok(value) => value,
                    Err(NotFound {}) => break,
                };
                send_job_or_leftover(&(*sh), &((*w).pins), cj.clone(), &mut ((*w).leftover));
            }
            return (
                false,
                Some(ActiveDirJob {
                    job: self_job.clone(),
                    parent_dir: Some(dir.clone()),
                }),
            );
        };
        if (((*w).local_stack).len() == 0usize)
            && (((*sh).2).load(std_sync_Ordering::Relaxed) > 0u32)
        {
            let mut give: usize = (((*child_jobs).len() + 1usize) / 2usize);
            for _i in 0..give {
                let mut cj: DirJob = match (|| -> Result<_, NotFound> {
                    Ok({ ((*child_jobs).pop().ok_or(NotFound {}))? })
                })() {
                    Ok(value) => value,
                    Err(NotFound {}) => break,
                };
                send_job_or_leftover(&(*sh), &((*w).pins), cj.clone(), &mut ((*w).leftover));
            }
            if ((*child_jobs).len() == 0usize) {
                return (
                    false,
                    Some(ActiveDirJob {
                        job: self_job.clone(),
                        parent_dir: Some(dir.clone()),
                    }),
                );
            };
        };
    };
    if ((*w).pin_budget > 0u32) && (((*w).pins).pinned_count() < (*w).pin_budget) {
        let mut need_refs: u32 = (((*child_jobs).len() as u32) + 1u32);
        let mut pin_opt: Option<std_os_DirPin> = ((*w).pins).pin_or_close(dir.clone(), need_refs);
        if let Some(pin) = (pin_opt) {
            for i in 0..(*child_jobs).len() {
                ((*child_jobs)[i]).parent_pin = Some(pin);
            }
            self_job.parent_pin = Some(pin);
        };
        ((*w).local_stack).reserve((*child_jobs).len());
        while ((*child_jobs).len() > 0usize) {
            let mut cj: DirJob = match (|| -> Result<_, NotFound> {
                Ok({ ((*child_jobs).pop().ok_or(NotFound {}))? })
            })() {
                Ok(value) => value,
                Err(NotFound {}) => break,
            };
            ((*w).local_stack).push(cj.clone());
        }
        return (
            false,
            Some(ActiveDirJob {
                job: self_job.clone(),
                parent_dir: None,
            }),
        );
    };
    ((*w).local_stack).reserve((*child_jobs).len());
    while ((*child_jobs).len() > 0usize) {
        let mut cj: DirJob = match (|| -> Result<_, NotFound> {
            Ok({ ((*child_jobs).pop().ok_or(NotFound {}))? })
        })() {
            Ok(value) => value,
            Err(NotFound {}) => break,
        };
        ((*w).local_stack).push(cj.clone());
    }
    (
        false,
        Some(ActiveDirJob {
            job: self_job.clone(),
            parent_dir: Some(dir.clone()),
        }),
    )
}

// pkg/walk/par_walk.blood:443
pub fn StealWorker_close(mut w: StealWorker, mut cur_active: Option<ActiveDirJob>) -> Vec<DirJob> {
    let StealWorker {
        pins: pins,
        pin_budget: _,
        local_stack: ls0,
        leftover: lo0,
        keep_scratch: keep_scratch,
    } = w.clone();
    let _ = keep_scratch.clone();
    let mut local_stack: Vec<DirJob> = ls0.clone();
    let mut leftover: Vec<DirJob> = lo0.clone();
    match cur_active.clone() {
        Some(oa) => {
            let ActiveDirJob {
                job: mut oj,
                parent_dir: op,
            } = oa.clone();
            match op.clone() {
                Some(od) => std_os_DirFd_close_quiet(od.clone()),
                None => (),
            };
            detach_job_pin(&mut (oj), &(pins));
            (leftover).push(oj.clone());
        }
        None => (),
    };
    while ((local_stack).len() > 0usize) {
        let mut lj: DirJob = match (|| -> Result<_, NotFound> {
            Ok({ ((local_stack).pop().ok_or(NotFound {}))? })
        })() {
            Ok(value) => value,
            Err(NotFound {}) => break,
        };
        detach_job_pin(&mut (lj), &(pins));
        (leftover).push(lj.clone());
    }
    for i in 0..(leftover).len() {
        if let Some(pin) = (((leftover)[i]).parent_pin) {
            (pins).release(pin);
            ((leftover)[i]).parent_pin = None;
        };
    }
    std_os_DirPinPool_close(pins.clone());
    leftover.clone()
}

// pkg/walk/par_walk.blood:478
pub fn build_root_ignore_with_tool_options(
    mut root_path: &[u8],
    mut root_dir: &std_os_DirFd,
    mut dots: DirMeta,
    mut policy: GitIgnorePolicy,
    mut global_ignore: &Option<String>,
    mut tool: ToolIgnore,
    mut iopts: IgnoreOptions,
    mut errors: &mut Vec<String>,
) -> RootIgnore {
    let mut report_non_utf8: bool =
        (iopts.report_non_utf8 || (matches!(tool, ToolIgnore::FdIgnore)));
    let mut root: Ignore = Ignore_empty();
    let mut global: Ignore = Ignore_empty();
    let mut global_loaded: bool = false;
    let mut in_repo: bool = false;
    let mut bad: Option<String> = None;
    raw_load_root_ignores_into(
        &mut (root),
        &mut (global),
        &mut (global_loaded),
        &mut (in_repo),
        root_path,
        dots.local_git,
        policy,
        &(*global_ignore),
        true,
        report_non_utf8,
        tool,
        iopts,
        &mut (bad),
        &mut (*errors),
    );
    load_open_dir_ignores_into(
        &mut (root),
        &(*root_dir),
        root_path,
        b"",
        dots,
        policy,
        in_repo,
        false,
        report_non_utf8,
        tool,
        iopts,
        &mut (bad),
        &mut (*errors),
    );
    RootIgnore {
        root: root.clone(),
        global: global.clone(),
        custom: Ignore_empty(),
        in_repo: in_repo,
        custom_on: !(iopts.no_ignore_files),
        custom_fold: iopts.ignore_file_case_insensitive,
    }
}

// pkg/walk/par_walk.blood:505
pub fn extend_dir_ignore_with_tool(
    mut dig: &mut DirIgnore,
    mut dir: &std_os_DirFd,
    mut display_dir: &[u8],
    mut dir_rel: &[u8],
    mut dots: DirMeta,
    mut policy: GitIgnorePolicy,
    mut tool: ToolIgnore,
    mut errors: &mut Vec<String>,
) -> bool {
    extend_dir_ignore_with_tool_options(
        &mut (*dig),
        &(*dir),
        display_dir,
        dir_rel,
        dots,
        policy,
        tool,
        IgnoreOptions_default(),
        &mut (*errors),
    )
}

// pkg/walk/par_walk.blood:514
pub fn extend_dir_ignore_with_tool_options(
    mut dig: &mut DirIgnore,
    mut dir: &std_os_DirFd,
    mut display_dir: &[u8],
    mut dir_rel: &[u8],
    mut dots: DirMeta,
    mut policy: GitIgnorePolicy,
    mut tool: ToolIgnore,
    mut iopts: IgnoreOptions,
    mut errors: &mut Vec<String>,
) -> bool {
    let mut dot_on: bool = !(iopts.no_ignore_dot);
    let mut has_tool: bool = (dot_on
        && match tool {
            ToolIgnore::Rgignore => dots.has_rgignore,
            ToolIgnore::FdIgnore => dots.has_fdignore,
        });
    if (matches!(dots.local_git, None))
        && !(dots.has_gitignore)
        && !(dot_on && dots.has_ignore)
        && !(has_tool)
    {
        return false;
    };
    let mut prev_repo: bool = (*dig).in_repo;
    let mut prev_hide: bool = (*dig).hide_root_git;
    let mut enter_nested_git: bool =
        ((matches!(dots.local_git, Some(_))) && !(matches!(policy, GitIgnorePolicy::Never)));
    if enter_nested_git {
        (*dig).in_repo = true;
        (*dig).hide_root_git = true;
    };
    let mut want_gi: bool = ((dots.has_gitignore && !(matches!(policy, GitIgnorePolicy::Never)))
        && ((*dig).in_repo || (matches!(policy, GitIgnorePolicy::Always))));
    if !(enter_nested_git) && !(want_gi) && !(dot_on && dots.has_ignore) && !(has_tool) {
        return (((*dig).in_repo != prev_repo) || ((*dig).hide_root_git != prev_hide));
    };
    let mut report_non_utf8: bool =
        (iopts.report_non_utf8 || (matches!(tool, ToolIgnore::FdIgnore)));
    let mut bad: Option<String> = None;
    if (((*dig).ig_slot).len() > 0usize) {
        let mut prev_rules: usize = ((((*dig).ig_slot)[0usize]).rules).len();
        let mut prev_raw: usize = ((((*dig).ig_slot)[0usize]).raw_rules).len();
        let mut prev_floor: usize = Ignore_peek_repo(&(((*dig).ig_slot)[0usize]));
        if enter_nested_git {
            let _ = Ignore_enter_repo(&mut (((*dig).ig_slot)[0usize]));
        };
        load_open_dir_ignores_into(
            &mut (((*dig).ig_slot)[0usize]),
            &(*dir),
            display_dir,
            dir_rel,
            dots,
            policy,
            (*dig).in_repo,
            enter_nested_git,
            report_non_utf8,
            tool,
            iopts,
            &mut (bad),
            &mut (*errors),
        );
        return (((((((((*dig).ig_slot)[0usize]).rules).len() != prev_rules)
            || (((((*dig).ig_slot)[0usize]).raw_rules).len() != prev_raw))
            || (Ignore_peek_repo(&(((*dig).ig_slot)[0usize])) != prev_floor))
            || ((*dig).in_repo != prev_repo))
            || ((*dig).hide_root_git != prev_hide));
    };
    let mut sub: Ignore = Ignore_empty();
    Ignore_set_fold(
        &mut (sub),
        if iopts.ignore_file_case_insensitive {
            CaseMode::Insensitive
        } else {
            CaseMode::Sensitive
        },
    );
    if enter_nested_git {
        let _ = Ignore_enter_repo(&mut (sub));
    };
    load_open_dir_ignores_into(
        &mut (sub),
        &(*dir),
        display_dir,
        dir_rel,
        dots,
        policy,
        (*dig).in_repo,
        enter_nested_git,
        report_non_utf8,
        tool,
        iopts,
        &mut (bad),
        &mut (*errors),
    );
    let mut has_new: bool = Ignore_has_any_rules(&(sub));
    if has_new {
        ((*dig).ig_slot).push(sub.clone());
    };
    ((has_new || ((*dig).in_repo != prev_repo)) || ((*dig).hide_root_git != prev_hide))
}

// pkg/walk/par_walk.blood:579
#[derive(Clone, Debug, PartialEq)]
pub struct DigBank {
    pub slots: Vec<DirIgnore>,
    pub refs: Vec<usize>,
    pub gens: Vec<usize>,
    pub free_slots: Vec<usize>,
    pub next_gen: usize,
}

// pkg/walk/par_walk.blood:587
pub fn DigBank_new() -> DigBank {
    DigBank {
        slots: vec![],
        refs: vec![],
        gens: vec![],
        free_slots: vec![],
        next_gen: 1usize,
    }
}

// pkg/walk/par_walk.blood:593
#[inline]
pub fn dig_gen(mut dig_id: usize) -> usize {
    (dig_id >> 32usize)
}

// pkg/walk/par_walk.blood:598
#[inline]
pub fn dig_slot_idx(mut dig_id: usize) -> usize {
    ((dig_id & 0xffff_ffffusize) - 1usize)
}

// pkg/walk/par_walk.blood:604
#[inline]
pub fn dig_slot(mut dig_id: usize) -> Option<usize> {
    let mut low: usize = (dig_id & 0xffff_ffffusize);
    if (low == 0usize) {
        None
    } else {
        Some((low - 1usize))
    }
}

// pkg/walk/par_walk.blood:612
#[inline]
pub fn DigBank_is_live(mut bank: &DigBank, mut idx: usize, mut dig_id: usize) -> bool {
    let mut refs: &[usize] = ((*bank).refs).as_slice();
    let mut gens: &[usize] = ((*bank).gens).as_slice();
    (((idx < refs.len()) && ((refs)[idx] != 0usize)) && ((gens)[idx] == dig_gen(dig_id)))
}

// pkg/walk/par_walk.blood:620
pub fn DigBank_snapshot(mut bank: &DigBank, mut dig_id: usize) -> DirIgnore {
    let mut idx: usize = match dig_slot(dig_id) {
        Some(value) => value,
        None => return DirIgnore_root(false),
    };
    if !(DigBank_is_live(&(*bank), idx, dig_id)) {
        return DirIgnore_root(false);
    };
    let mut slots: &[DirIgnore] = ((*bank).slots).as_slice();
    DirIgnore_clone_state(&((slots)[idx]))
}

// pkg/walk/par_walk.blood:631
pub fn DigBank_live_slots(mut bank: &DigBank) -> usize {
    let mut live: usize = 0;
    for r in ((*bank).refs).iter().cloned() {
        if (r != 0usize) {
            live += 1usize;
        };
    }
    live
}

// pkg/walk/par_walk.blood:643
pub fn bank_dec_one(mut bank: &mut DigBank, mut dig_id: usize) -> () {
    let mut idx: usize = match dig_slot(dig_id) {
        Some(value) => value,
        None => return (),
    };
    if !(DigBank_is_live(&(*bank), idx, dig_id)) {
        return ();
    };
    if (((*bank).refs)[idx] <= 1usize) {
        ((*bank).refs)[idx] = 0usize;
        ((*bank).slots)[idx] = DirIgnore_root(false);
        ((*bank).free_slots).push(idx);
    } else {
        ((*bank).refs)[idx] = (((*bank).refs)[idx] - 1usize);
    };
}

// pkg/walk/par_walk.blood:659
pub fn release_dig(mut dig_mx: &std_sync_Mutex<DigBank>, mut dig_id: usize) -> () {
    if (dig_id == 0usize) {
        return ();
    };
    (*dig_mx).with(|bank| bank_dec_one(&mut (*bank), dig_id));
}

// pkg/walk/par_walk.blood:668
pub fn retain_dig(
    mut dig_mx: &std_sync_Mutex<DigBank>,
    mut dig_id: usize,
    mut extra_refs: usize,
) -> () {
    if ((dig_id == 0usize) || (extra_refs == 0usize)) {
        return ();
    };
    (*dig_mx).with(|bank| {
        if let Some(value) = (dig_slot(dig_id))
            && DigBank_is_live(&(*bank), value, dig_id)
        {
            ((*bank).refs)[value] += extra_refs
        }
    });
}

// pkg/walk/par_walk.blood:679
pub fn DigBank_take(mut bank: &mut DigBank, mut dig_id: usize) -> DirIgnore {
    let mut idx: usize = match dig_slot(dig_id) {
        Some(value) => value,
        None => return DirIgnore_root(false),
    };
    if !(DigBank_is_live(&(*bank), idx, dig_id)) {
        return DirIgnore_root(false);
    };
    if (((*bank).refs)[idx] <= 1usize) {
        ((*bank).refs)[idx] = 0usize;
        ((*bank).free_slots).push(idx);
        return match (|| -> Result<_, NotFound> {
            Ok({ (((*bank).slots).replace(idx, DirIgnore_root(false)))? })
        })() {
            Ok(value) => value,
            Err(NotFound {}) => DirIgnore_root(false),
        };
    };
    ((*bank).refs)[idx] = (((*bank).refs)[idx] - 1usize);
    DirIgnore_clone_state(&(((*bank).slots)[idx]))
}

// pkg/walk/par_walk.blood:695
pub fn DigBank_release(mut bank: &mut DigBank, mut dig_id: usize) -> () {
    bank_dec_one(&mut (*bank), dig_id);
}

// pkg/walk/par_walk.blood:701
pub fn DigBank_publish(mut bank: &mut DigBank, mut dig: DirIgnore, mut init_refs: usize) -> usize {
    bank_publish(&mut (*bank), dig.clone(), init_refs, 0usize)
}

// pkg/walk/par_walk.blood:712
pub fn publish_and_release_dig(
    mut dig_mx: &std_sync_Mutex<DigBank>,
    mut dig: DirIgnore,
    mut init_refs: usize,
    mut old_dig_id: usize,
) -> usize {
    if (init_refs == 0usize) {
        release_dig(&(*dig_mx), old_dig_id);
        return 0usize;
    };
    let mut slot: Option<DirIgnore> = Some(dig.clone());
    (*dig_mx).with(|bank| {
        let mut d: DirIgnore = match std::mem::replace(&mut (slot), None) {
            Some(v) => v,
            None => DirIgnore_root(false),
        };
        bank_publish(&mut (*bank), d.clone(), init_refs, old_dig_id)
    })
}

// pkg/walk/par_walk.blood:736
pub fn bank_publish(
    mut bank: &mut DigBank,
    mut dig: DirIgnore,
    mut init_refs: usize,
    mut old_dig_id: usize,
) -> usize {
    if (old_dig_id != 0usize) {
        bank_dec_one(&mut (*bank), old_dig_id);
    };
    if (init_refs == 0usize) {
        return 0usize;
    };
    let mut d: DirIgnore = dig.clone();
    let mut _gen: usize = ((*bank).next_gen & 0xffff_ffffusize);
    let mut next: usize = ((_gen + 1usize) & 0xffff_ffffusize);
    (*bank).next_gen = if (next == 0usize) { 1usize } else { next };
    let mut idx: usize = match (((*bank).free_slots).pop().ok_or(NotFound {})) {
        Ok(free_idx) => {
            ((*bank).slots)[free_idx] = d.clone();
            ((*bank).refs)[free_idx] = init_refs;
            ((*bank).gens)[free_idx] = _gen;
            free_idx
        }
        Err(NotFound {}) => {
            let mut n: usize = ((*bank).slots).len();
            ((*bank).slots).push(d.clone());
            ((*bank).refs).push(init_refs);
            ((*bank).gens).push(_gen);
            n
        }
    };
    ((_gen << 32usize) | (idx + 1usize))
}

// pkg/walk/par_walk.blood:767
pub fn publish_dig(
    mut dig_mx: &std_sync_Mutex<DigBank>,
    mut dig: DirIgnore,
    mut init_refs: usize,
) -> usize {
    publish_and_release_dig(&(*dig_mx), dig.clone(), init_refs, 0usize)
}

// pkg/walk/par_walk.blood:773
pub fn resolve_dig(mut dig_mx: &std_sync_Mutex<DigBank>, mut dig_id: usize) -> DirIgnore {
    if (dig_id == 0usize) {
        return DirIgnore_root(false);
    };
    (*dig_mx).with(|bank| DigBank_take(&mut (*bank), dig_id))
}
