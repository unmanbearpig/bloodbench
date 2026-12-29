// Ported from apps/bgrep/walk/reorder_sink.blood (Blood 0.0.19, MIT, Anomaly).
// apps/bgrep/walk/reorder_sink.blood:7
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct ReorderCaps {
    pub soft_cap: usize,
    pub hard_cap: usize,
    pub flush_bytes: usize,
}

// apps/bgrep/walk/reorder_sink.blood:9
pub fn default_reorder_caps() -> ReorderCaps {
    ReorderCaps {
        soft_cap: REORDER_SOFT_CAP,
        hard_cap: REORDER_HARD_CAP,
        flush_bytes: FLUSH_COALESCE_BYTES,
    }
}

// apps/bgrep/walk/reorder_sink.blood:13
pub fn sanitize_caps(mut caps: ReorderCaps) -> ReorderCaps {
    let mut eff_flush: usize = if (caps.flush_bytes == 0) {
        4096
    } else {
        caps.flush_bytes
    };
    let mut eff_soft: usize = if (caps.soft_cap == 0) {
        eff_flush
    } else {
        caps.soft_cap
    };
    let mut eff_hard: usize = if (caps.hard_cap < eff_soft) {
        eff_soft
    } else {
        caps.hard_cap
    };
    ReorderCaps {
        soft_cap: eff_soft,
        hard_cap: eff_hard,
        flush_bytes: eff_flush,
    }
}

// apps/bgrep/walk/reorder_sink.blood:22
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct ParDirOutcome {
    pub matched: bool,
    pub had_error: bool,
    pub peak_buffered_bytes: usize,
}

// apps/bgrep/walk/reorder_sink.blood:25
#[derive(Clone, Debug, PartialEq, Copy)]
pub enum PlanStep {
    Files { batch_idx: u32 },
    SubDir { child_dir_id: u32 },
}

// apps/bgrep/walk/reorder_sink.blood:27
#[derive(Clone, Debug, PartialEq)]
pub struct BatchResult {
    pub out: Bytes,
    pub errs: Vec<String>,
    pub totals: Totals,
    pub matched: bool,
    pub had_error: bool,
    pub starts_with_sep: bool,
    pub set_printed_any: bool,
}

// apps/bgrep/walk/reorder_sink.blood:37
pub const ROOT_DFS_HI: usize = 4_611_686_018_427_387_904;

// apps/bgrep/walk/reorder_sink.blood:39
#[derive(Clone, Debug, PartialEq)]
pub struct DirSlot {
    pub dir_rel: Bytes,
    pub dir_cstr: Bytes,
    pub rel_off: u32,
    pub parent_dir_id: u32,
    pub parent_step_idx: u32,
    pub dfs_lo: usize,
    pub dfs_hi: usize,
    pub listed: bool,
    pub errors_emitted: bool,
    pub walk_errors: Vec<String>,
    pub plan: Vec<PlanStep>,
    pub batches: Vec<Option<BatchResult>>,
    pub batch_done: Vec<bool>,
}

// apps/bgrep/walk/reorder_sink.blood:55
#[derive(Clone, Debug, PartialEq)]
pub struct DirTask {
    pub dir_id: u32,
    pub dfs_key: usize,
    pub depth: u32,
    pub rel: Bytes,
    pub path_cstr: Bytes,
    pub rel_off: u32,
    pub dig_id: usize,
    pub ancestors: Vec<DevIno>,
    pub inline_ok: bool,
}

// apps/bgrep/walk/reorder_sink.blood:68
#[derive(Clone, Debug, PartialEq)]
pub struct FileBatch {
    pub names: Bytes,
    pub spans: Vec<walk_RawDirItem>,
    pub order_pos: u32,
}

// apps/bgrep/walk/reorder_sink.blood:74
#[derive(Clone, Debug, PartialEq)]
pub struct FileTask {
    pub dir_id: u32,
    pub dfs_key: usize,
    pub step_idx: u32,
    pub batch_idx: u32,
    pub at: u32,
    pub names: Bytes,
    pub spans: Vec<walk_RawDirItem>,
    pub reserved: usize,
    pub deferred_huge: bool,
}

// apps/bgrep/walk/reorder_sink.blood:86
#[derive(Clone, Debug, PartialEq)]
pub enum WorkItem {
    Dir { value: DirTask },
    Files { value: FileTask },
}

// apps/bgrep/walk/reorder_sink.blood:89
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct FrontierFrame {
    pub dir_id: u32,
    pub step_idx: u32,
}

// apps/bgrep/walk/reorder_sink.blood:91
#[derive(Clone, Debug, PartialEq)]
pub struct PendingChildDir {
    pub rel: Bytes,
    pub path_cstr: Bytes,
    pub rel_off: u32,
    pub order_pos: u32,
}

// apps/bgrep/walk/reorder_sink.blood:93
#[derive(Clone, Debug, PartialEq)]
pub struct WalkState {
    pub dirs: Vec<DirSlot>,
    pub dig_bank: walk_DigBank,
    pub work_heap: Vec<WorkItem>,
    pub frontier: Vec<FrontierFrame>,
    pub coalesce_out: Bytes,
    pub spare_out: Bytes,
    pub free_bufs: Vec<Bytes>,
    pub coalesce_err: Vec<String>,
    pub buffered_bytes: usize,
    pub in_flight_reserved: usize,
    pub active_flush_bytes: usize,
    pub peak_buffered_bytes: usize,
    pub pending_units: usize,
    pub parked_waiters: usize,
    pub flushing: bool,
    pub printed_any: bool,
    pub totals: Totals,
    pub matched: bool,
    pub had_error: bool,
    pub epipe: bool,
    pub write_errno: i32,
    pub flushes_done: usize,
    pub heap_scan_queue: Vec<usize>,
}

// apps/bgrep/walk/reorder_sink.blood:120
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct PopCfg {
    pub cancelled: bool,
    pub quiet: bool,
}

// apps/bgrep/walk/reorder_sink.blood:121
#[derive(Clone, Debug, PartialEq)]
pub enum PopOutcome {
    Work {
        item: WorkItem,
        out_buf: Bytes,
        dir_rel: Bytes,
        dir_cstr: Bytes,
        rel_off: u32,
    },
    Wait,
    Done,
}

// apps/bgrep/walk/reorder_sink.blood:124
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct WalkRunCfg {
    pub color: bool,
    pub sink_mode: SinkMode,
    pub caps: ReorderCaps,
    pub sub_batch_cap: usize,
    pub unit_reserve: usize,
    pub max_free_bufs: usize,
}

// apps/bgrep/walk/reorder_sink.blood:133
#[derive(Clone, Debug, PartialEq)]
pub struct FlushLease {
    pub took: bool,
    pub out_chunk: Bytes,
    pub err_chunk: Vec<String>,
    pub wake_n: usize,
    pub close_wake: bool,
}

// apps/bgrep/walk/reorder_sink.blood:141
pub fn new_dir_slot(
    mut parent_dir_id: u32,
    mut parent_step_idx: u32,
    mut dfs_lo: usize,
    mut dfs_hi: usize,
) -> DirSlot {
    DirSlot {
        dir_rel: Vec::<u8>::new(),
        dir_cstr: Vec::<u8>::new(),
        rel_off: 0,
        parent_dir_id: parent_dir_id,
        parent_step_idx: parent_step_idx,
        dfs_lo: dfs_lo,
        dfs_hi: dfs_hi,
        listed: false,
        errors_emitted: false,
        walk_errors: vec![],
        plan: vec![],
        batches: vec![],
        batch_done: vec![],
    }
}

// apps/bgrep/walk/reorder_sink.blood:149
#[inline]
pub fn live_reorder_bytes(mut st: &WalkState) -> usize {
    (((*st).buffered_bytes + ((*st).coalesce_out).len()) + (*st).active_flush_bytes)
}

// apps/bgrep/walk/reorder_sink.blood:153
pub fn is_exact_frontier_step(mut st: &WalkState, mut dir_id: u32, mut step_idx: u32) -> bool {
    if (((*st).frontier).len() == 0) {
        return false;
    };
    let mut f: FrontierFrame = ((*st).frontier)[(((*st).frontier).len() - 1)];
    let mut fd: usize = (f.dir_id as usize);
    ((((fd < ((*st).dirs).len()) && (((*st).dirs)[fd]).listed) && (f.dir_id == dir_id))
        && (f.step_idx == step_idx))
}

// apps/bgrep/walk/reorder_sink.blood:160
pub fn is_exact_frontier_item(mut st: &WalkState, mut item: &WorkItem) -> bool {
    if (((*st).frontier).len() == 0) {
        return false;
    };
    let mut f: FrontierFrame = ((*st).frontier)[(((*st).frontier).len() - 1)];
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

// apps/bgrep/walk/reorder_sink.blood:182
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct FrontierBounds {
    pub dir_id: u32,
    pub step_idx: u32,
    pub has_slot: bool,
    pub f_step_lo: usize,
    pub f_hi: usize,
    pub f_hi_key: usize,
    pub has_exact: bool,
    pub exact_hi: usize,
}

// apps/bgrep/walk/reorder_sink.blood:193
pub fn frontier_bounds(mut st: &WalkState) -> FrontierBounds {
    let mut f: FrontierFrame = ((*st).frontier)[(((*st).frontier).len() - 1)];
    let mut fd: usize = (f.dir_id as usize);
    if (fd >= ((*st).dirs).len()) {
        return FrontierBounds {
            dir_id: f.dir_id,
            step_idx: f.step_idx,
            has_slot: false,
            f_step_lo: 0,
            f_hi: usize::MAX,
            f_hi_key: usize::MAX,
            has_exact: false,
            exact_hi: 0,
        };
    };
    let mut f_lo: usize = (((*st).dirs)[fd]).dfs_lo;
    let mut f_hi: usize = (((*st).dirs)[fd]).dfs_hi;
    let mut f_hi_key: usize = if (f_hi > f_lo) { (f_hi - 1) } else { f_hi };
    if !((((*st).dirs)[fd]).listed) {
        return FrontierBounds {
            dir_id: f.dir_id,
            step_idx: f.step_idx,
            has_slot: true,
            f_step_lo: f_lo,
            f_hi: f_hi,
            f_hi_key: f_hi_key,
            has_exact: true,
            exact_hi: f_lo,
        };
    };
    let mut n_steps: usize = ((((*st).dirs)[fd]).plan).len();
    let mut step: usize = (f.step_idx as usize);
    let mut span: usize = if (f_hi > f_lo) { (f_hi - f_lo) } else { 0 };
    let mut stride: usize = if (n_steps > 0) && (n_steps < usize::MAX) && (span >= (n_steps + 1)) {
        (span / (n_steps + 1))
    } else {
        0
    };
    let mut f_step_lo: usize = if (stride > 0) {
        if (step <= n_steps) {
            (f_lo + (stride * step))
        } else {
            f_hi
        }
    } else {
        f_lo
    };
    let mut has_exact: bool = true;
    let mut exact_hi: usize = if (step < n_steps) {
        match ((((*st).dirs)[fd]).plan)[step] {
            PlanStep::SubDir {
                child_dir_id: child_dir_id,
            } => {
                let mut cid: usize = (child_dir_id as usize);
                if (cid < ((*st).dirs).len()) {
                    (((*st).dirs)[cid]).dfs_lo
                } else {
                    f_hi_key
                }
            }
            PlanStep::Files { .. } => f_step_lo,
        }
    } else {
        f_hi_key
    };
    FrontierBounds {
        dir_id: f.dir_id,
        step_idx: f.step_idx,
        has_slot: true,
        f_step_lo: f_step_lo,
        f_hi: f_hi,
        f_hi_key: f_hi_key,
        has_exact: has_exact,
        exact_hi: exact_hi,
    }
}

// apps/bgrep/walk/reorder_sink.blood:240
pub fn is_under_frontier(mut st: &WalkState, mut item: &WorkItem, mut fb: FrontierBounds) -> bool {
    let mut cur: u32 = match (*item).clone() {
        WorkItem::Dir { value: dt } => dt.dir_id,
        WorkItem::Files { value: ft } => ft.dir_id,
    };
    if (cur == fb.dir_id) {
        return match (*item).clone() {
            WorkItem::Dir { value: _ } => true,
            WorkItem::Files { value: ft } => (ft.step_idx >= fb.step_idx),
        };
    };
    if (cur == 0) {
        return false;
    };
    let mut cur_idx: usize = (cur as usize);
    if (cur_idx >= ((*st).dirs).len()) {
        return false;
    };
    if fb.has_slot
        && (((((*st).dirs)[cur_idx]).dfs_lo < fb.f_step_lo)
            || ((((*st).dirs)[cur_idx]).dfs_hi > fb.f_hi))
    {
        return false;
    };
    let mut guard: usize = (((*st).dirs).len() + 1);
    while (cur != 0) && (guard > 0) {
        guard -= 1;
        let mut idx: usize = (cur as usize);
        if (idx >= ((*st).dirs).len()) {
            return false;
        };
        let mut p: u32 = (((*st).dirs)[idx]).parent_dir_id;
        if (p == fb.dir_id) {
            return ((((*st).dirs)[idx]).parent_step_idx >= fb.step_idx);
        };
        cur = p;
    }
    false
}

// apps/bgrep/walk/reorder_sink.blood:264
#[inline]
pub fn work_item_key(mut w: &WorkItem) -> usize {
    match (*w).clone() {
        WorkItem::Dir { value: d } => d.dfs_key,
        WorkItem::Files { value: f } => f.dfs_key,
    }
}

// apps/bgrep/walk/reorder_sink.blood:268
pub fn heap_sift_up(mut heap: &mut Vec<WorkItem>, mut start: usize) -> () {
    let mut i: usize = start;
    while (i > 0) {
        let mut p: usize = ((i - 1) / 2);
        if (work_item_key(&((*heap)[i])) >= work_item_key(&((*heap)[p]))) {
            break;
        };
        (*heap).swap(i, p);
        i = p;
    }
}

// apps/bgrep/walk/reorder_sink.blood:278
pub fn work_heap_push(mut heap: &mut Vec<WorkItem>, mut item: WorkItem) -> () {
    let mut i: usize = (*heap).len();
    (*heap).push(item.clone());
    heap_sift_up(&mut (*heap), i);
}

// apps/bgrep/walk/reorder_sink.blood:284
pub fn work_heap_remove_at(mut heap: &mut Vec<WorkItem>, mut idx: usize) -> Option<WorkItem> {
    let mut n: usize = (*heap).len();
    if (idx >= n) {
        return None;
    };
    let mut last: usize = (n - 1);
    if (idx != last) {
        (*heap).swap(idx, last);
    };
    let mut out: WorkItem =
        match (|| -> Result<_, NotFound> { Ok({ ((*heap).pop().ok_or(NotFound {}))? }) })() {
            Ok(value) => value,
            Err(NotFound {}) => return None,
        };
    let mut m: usize = (*heap).len();
    if (idx < m) {
        if (idx > 0)
            && (work_item_key(&((*heap)[idx])) < work_item_key(&((*heap)[((idx - 1) / 2)])))
        {
            heap_sift_up(&mut (*heap), idx);
        } else {
            let mut i: usize = idx;
            {
                loop {
                    let mut l: usize = ((i * 2) + 1);
                    if (l >= m) {
                        break;
                    };
                    let mut r: usize = (l + 1);
                    let mut s: usize = if (r < m)
                        && (work_item_key(&((*heap)[r])) < work_item_key(&((*heap)[l])))
                    {
                        r
                    } else {
                        l
                    };
                    if (work_item_key(&((*heap)[i])) <= work_item_key(&((*heap)[s]))) {
                        break;
                    };
                    (*heap).swap(i, s);
                    i = s;
                }
            };
        };
    };
    Some(out.clone())
}

// apps/bgrep/walk/reorder_sink.blood:310
pub fn is_deferred_blocked(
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

// apps/bgrep/walk/reorder_sink.blood:318
#[inline]
pub fn heap_key_admissible_branch(
    mut k: usize,
    mut fb: FrontierBounds,
    mut allow_under: bool,
    mut has_under: bool,
    mut best_key: usize,
) -> bool {
    ((fb.has_exact && (k <= fb.exact_hi))
        || ((allow_under && (k <= fb.f_hi_key)) && (!(has_under) || (k < best_key))))
}

// apps/bgrep/walk/reorder_sink.blood:322
pub fn find_admissible_index(
    mut st: &mut WalkState,
    mut cfg: WalkRunCfg,
    mut stop_on_first: bool,
) -> Option<(usize, bool)> {
    let mut len: usize = ((*st).work_heap).len();
    if (len == 0) {
        return None;
    };
    let mut live: usize = live_reorder_bytes(&(*st));
    if ((live + (*st).in_flight_reserved) < cfg.caps.soft_cap) {
        return Some((0, is_exact_frontier_item(&(*st), &(((*st).work_heap)[0]))));
    };
    if (*st).flushing && (live >= cfg.caps.hard_cap) {
        return None;
    };
    if is_exact_frontier_item(&(*st), &(((*st).work_heap)[0])) {
        return Some((0, true));
    };
    if (((*st).frontier).len() == 0) {
        return None;
    };
    let mut allow_under: bool = ((live + (*st).in_flight_reserved) < cfg.caps.hard_cap);
    let mut fb: FrontierBounds = frontier_bounds(&(*st));
    let mut under_idx: Option<usize> = None;
    let mut best_key: usize = usize::MAX;
    let mut k0: usize = work_item_key(&(((*st).work_heap)[0]));
    let mut can_exact0: bool = (fb.has_exact && (k0 <= fb.exact_hi));
    let mut can_under0: bool = (allow_under && (k0 <= fb.f_hi_key));
    if !(can_exact0) && !(can_under0) {
        return None;
    };
    if can_under0
        && !(is_deferred_blocked(&(*st), &(((*st).work_heap)[0]), live, cfg.caps.soft_cap))
        && is_under_frontier(&(*st), &(((*st).work_heap)[0]), fb)
    {
        if stop_on_first {
            return Some((0, false));
        };
        under_idx = Some(0);
        best_key = k0;
    };
    let mut has_under: bool = matches!(under_idx, Some(_));
    if ((len == 1) || (!(can_exact0) && has_under)) {
        return match under_idx {
            Some(j) => Some((j, false)),
            None => None,
        };
    };
    let mut push1: bool = heap_key_admissible_branch(
        work_item_key(&(((*st).work_heap)[1])),
        fb,
        allow_under,
        has_under,
        best_key,
    );
    let mut push2: bool = ((len > 2)
        && heap_key_admissible_branch(
            work_item_key(&(((*st).work_heap)[2])),
            fb,
            allow_under,
            has_under,
            best_key,
        ));
    if !(push1) && !(push2) {
        return match under_idx {
            Some(j) => Some((j, false)),
            None => None,
        };
    };
    ((*st).heap_scan_queue).clear();
    if push1 {
        ((*st).heap_scan_queue).push(1);
    };
    if push2 {
        ((*st).heap_scan_queue).push(2);
    };
    let mut head: usize = 0;
    while (head < ((*st).heap_scan_queue).len()) {
        let mut i: usize = ((*st).heap_scan_queue)[head];
        head += 1;
        let mut k: usize = work_item_key(&(((*st).work_heap)[i]));
        let mut can_exact: bool = (fb.has_exact && (k <= fb.exact_hi));
        let mut can_under: bool =
            ((allow_under && (k <= fb.f_hi_key)) && (!(has_under) || (k < best_key)));
        if !(can_exact) && !(can_under) {
            continue;
        };
        if can_exact && is_exact_frontier_item(&(*st), &(((*st).work_heap)[i])) {
            return Some((i, true));
        };
        if can_under
            && !(is_deferred_blocked(&(*st), &(((*st).work_heap)[i]), live, cfg.caps.soft_cap))
            && is_under_frontier(&(*st), &(((*st).work_heap)[i]), fb)
        {
            if stop_on_first {
                return Some((i, false));
            };
            under_idx = Some(i);
            best_key = k;
            has_under = true;
            if !(can_exact) {
                continue;
            };
        };
        let mut l: usize = ((i * 2) + 1);
        if (l < len) {
            if heap_key_admissible_branch(
                work_item_key(&(((*st).work_heap)[l])),
                fb,
                allow_under,
                has_under,
                best_key,
            ) {
                ((*st).heap_scan_queue).push(l);
            };
            let mut r: usize = (l + 1);
            if (r < len)
                && heap_key_admissible_branch(
                    work_item_key(&(((*st).work_heap)[r])),
                    fb,
                    allow_under,
                    has_under,
                    best_key,
                )
            {
                ((*st).heap_scan_queue).push(r);
            };
        };
    }
    match under_idx {
        Some(j) => Some((j, false)),
        None => None,
    }
}

// apps/bgrep/walk/reorder_sink.blood:391
pub fn wake_budget_for(
    mut qlen: usize,
    mut parked: usize,
    mut room: usize,
    mut unit_res: usize,
) -> usize {
    let mut by_mem: usize = if (unit_res > 0) {
        ((room / unit_res) + 1)
    } else {
        qlen
    };
    let mut cap: usize = if (qlen < by_mem) { qlen } else { by_mem };
    if (parked < cap) {
        cap = parked;
    };
    if (cap == 0) { 1 } else { cap }
}

// apps/bgrep/walk/reorder_sink.blood:398
pub fn admissible_wake_budget(mut st: &mut WalkState, mut cfg: WalkRunCfg) -> usize {
    let mut qlen: usize = ((*st).work_heap).len();
    if ((qlen == 0) || ((*st).parked_waiters == 0)) {
        return 0;
    };
    if let None = (find_admissible_index(&mut (*st), cfg, true)) {
        return 0;
    };
    let mut used: usize = (live_reorder_bytes(&(*st)) + (*st).in_flight_reserved);
    if (used >= cfg.caps.hard_cap) {
        return 1;
    };
    let mut ceiling: usize = if (used >= cfg.caps.soft_cap) {
        cfg.caps.hard_cap
    } else {
        cfg.caps.soft_cap
    };
    wake_budget_for(
        qlen,
        (*st).parked_waiters,
        (ceiling - used),
        cfg.unit_reserve,
    )
}

// apps/bgrep/walk/reorder_sink.blood:408
pub fn pop_work_item(mut st: &mut WalkState, mut cfg: WalkRunCfg, mut pcfg: PopCfg) -> PopOutcome {
    if ((pcfg.cancelled || (*st).epipe) || ((*st).write_errno != 0)) {
        let mut dropped: usize = ((*st).work_heap).len();
        release_heap_digs(&mut (*st));
        ((*st).work_heap).clear();
        (*st).pending_units = if ((*st).pending_units >= dropped) {
            ((*st).pending_units - dropped)
        } else {
            0
        };
        return PopOutcome::Done;
    };
    if ((*st).pending_units == 0) {
        return PopOutcome::Done;
    };
    if let Some((idx, is_exact)) = (find_admissible_index(&mut (*st), cfg, false)) {
        if let Some(item) = (work_heap_remove_at(&mut ((*st).work_heap), idx)) {
            return match item.clone() {
                WorkItem::Dir { value: dt } => {
                    let mut inl: bool = ((cfg.caps.soft_cap >= 131_072)
                        && ((live_reorder_bytes(&(*st)) + (*st).in_flight_reserved)
                            < cfg.caps.soft_cap));
                    let mut dob: Bytes = if inl && !(pcfg.quiet) {
                        match (|| -> Result<_, NotFound> {
                            Ok({ (((*st).free_bufs).pop().ok_or(NotFound {}))? })
                        })() {
                            Ok(value) => value,
                            Err(NotFound {}) => Vec::<u8>::new(),
                        }
                    } else {
                        Vec::<u8>::new()
                    };
                    PopOutcome::Work {
                        item: WorkItem::Dir {
                            value: DirTask {
                                inline_ok: inl,
                                ..dt.clone()
                            },
                        },
                        out_buf: dob.clone(),
                        dir_rel: Vec::<u8>::new(),
                        dir_cstr: Vec::<u8>::new(),
                        rel_off: 0,
                    }
                }
                WorkItem::Files { value: ft } => {
                    let mut resv: usize = if is_exact { 0 } else { cfg.unit_reserve };
                    (*st).in_flight_reserved += resv;
                    let mut ob: Bytes = if pcfg.quiet {
                        Vec::<u8>::new()
                    } else {
                        match (|| -> Result<_, NotFound> {
                            Ok({ (((*st).free_bufs).pop().ok_or(NotFound {}))? })
                        })() {
                            Ok(value) => value,
                            Err(NotFound {}) => Vec::<u8>::new(),
                        }
                    };
                    let mut ds_i: usize = (ft.dir_id as usize);
                    PopOutcome::Work {
                        item: WorkItem::Files {
                            value: FileTask {
                                reserved: resv,
                                ..ft.clone()
                            },
                        },
                        out_buf: ob.clone(),
                        dir_rel: ((((*st).dirs)[ds_i]).dir_rel).clone(),
                        dir_cstr: ((((*st).dirs)[ds_i]).dir_cstr).clone(),
                        rel_off: (((*st).dirs)[ds_i]).rel_off,
                    }
                }
            };
        };
    };
    (*st).parked_waiters += 1;
    PopOutcome::Wait
}

// apps/bgrep/walk/reorder_sink.blood:445
pub fn push_group_sep_if_needed(mut dst: &mut Bytes, mut opts: &Options) -> usize {
    if use_heading(&(*opts)) {
        (*dst).push(record_term(&(*opts)));
        1
    } else if (matches!(file_shape(&(*opts)), Shape::Context)) && !((*opts).json) {
        match (*opts).context_separator.clone() {
            Some(sep) => {
                (*dst).extend_from_slice((sep).as_bytes());
                if (*opts).crlf {
                    (*dst).extend_from_slice(("\r\n").as_bytes());
                } else {
                    (*dst).push(record_term(&(*opts)));
                };
                (sep.len() + (if (*opts).crlf { 2 } else { 1 }))
            }
            None => 0,
        }
    } else {
        0
    }
}

// apps/bgrep/walk/reorder_sink.blood:460
pub fn recycle_buf(mut st: &mut WalkState, mut buf: Bytes, mut max_free: usize) -> () {
    if ((buf).capacity() > 0)
        && ((buf).capacity() <= SUB_BATCH_MAX)
        && (((*st).free_bufs).len() < max_free)
    {
        let mut b: Bytes = buf.clone();
        (b).clear();
        ((*st).free_bufs).push(b.clone());
    };
}

// apps/bgrep/walk/reorder_sink.blood:468
pub fn take_batch_slot(
    mut slots: &mut Vec<Option<BatchResult>>,
    mut idx: usize,
) -> Option<BatchResult> {
    let mut tail: usize = (*slots).len();
    (*slots).push(None);
    (*slots).swap(idx, tail);
    match (|| -> Result<_, NotFound> { Ok({ ((*slots).pop().ok_or(NotFound {}))? }) })() {
        Ok(value) => value,
        Err(NotFound {}) => None,
    }
}

// apps/bgrep/walk/reorder_sink.blood:475
pub fn append_batch_to_coalesce(
    mut st: &mut WalkState,
    mut batch: &mut BatchResult,
    mut opts: &Options,
    mut max_free: usize,
) -> () {
    Totals_add(&mut ((*st).totals), (*batch).totals);
    if (*batch).matched {
        (*st).matched = true;
    };
    if (*batch).had_error {
        (*st).had_error = true;
    };
    ((*st).coalesce_err).append_move(std::mem::take(&mut ((*batch).errs)));
    if !((*opts).quiet) && (((*batch).out).len() > 0) {
        let mut sep: bool = (((*st).printed_any && (*batch).starts_with_sep)
            && (use_heading(&(*opts))
                || ((matches!(file_shape(&(*opts)), Shape::Context)) && !((*opts).json))));
        if (((*st).coalesce_out).len() == 0) && !(sep) {
            let mut old: Bytes = (*st).coalesce_out.clone();
            (*st).coalesce_out = (*batch).out.clone();
            (*batch).out = old.clone();
        } else {
            if sep {
                let _ = push_group_sep_if_needed(&mut ((*st).coalesce_out), &(*opts));
            };
            ((*st).coalesce_out).extend_from_slice(&(((*batch).out).as_slice()));
        };
    };
    if (*batch).set_printed_any {
        (*st).printed_any = true;
    };
    let mut swapped: Bytes = (*batch).out.clone();
    (*batch).out = Vec::<u8>::new();
    recycle_buf(&mut (*st), swapped.clone(), max_free);
}

// apps/bgrep/walk/reorder_sink.blood:497
pub fn store_or_merge_dir_batch(
    mut st: &mut WalkState,
    mut d_idx: usize,
    mut b_idx: usize,
    mut incoming: BatchResult,
    mut is_done: bool,
    mut opts: &Options,
    mut max_free: usize,
) -> () {
    if ((d_idx >= ((*st).dirs).len()) || (b_idx >= ((((*st).dirs)[d_idx]).batches).len())) {
        return ();
    };
    let mut batch: BatchResult = incoming.clone();
    if Options_stop_on_match(&(*opts)) && batch.matched {
        (*st).matched = true;
        release_heap_digs(&mut (*st));
        ((*st).work_heap).clear();
        (*st).pending_units = 0;
    };
    (*st).buffered_bytes += (batch.out).len();
    let mut merged: BatchResult = match take_batch_slot(&mut ((((*st).dirs)[d_idx]).batches), b_idx)
    {
        None => batch.clone(),
        Some(prev_in) => {
            let mut prev: BatchResult = prev_in.clone();
            Totals_add(&mut (prev.totals), batch.totals);
            if batch.matched {
                prev.matched = true;
            };
            if batch.had_error {
                prev.had_error = true;
            };
            (prev.errs).append_move(std::mem::take(&mut (batch.errs)));
            if !((*opts).quiet) && ((batch.out).len() > 0) {
                if prev.set_printed_any && batch.starts_with_sep {
                    (*st).buffered_bytes += push_group_sep_if_needed(&mut (prev.out), &(*opts));
                };
                (prev.out).extend_from_slice(&((batch.out).as_slice()));
            };
            if !(prev.set_printed_any) {
                prev.starts_with_sep = batch.starts_with_sep;
            };
            if batch.set_printed_any {
                prev.set_printed_any = true;
            };
            recycle_buf(&mut (*st), batch.out.clone(), max_free);
            prev.clone()
        }
    };
    ((((*st).dirs)[d_idx]).batches)[b_idx] = Some(merged.clone());
    if is_done {
        ((((*st).dirs)[d_idx]).batch_done)[b_idx] = true;
    };
    let mut peak: usize = live_reorder_bytes(&(*st));
    if (peak > (*st).peak_buffered_bytes) {
        (*st).peak_buffered_bytes = peak;
    };
}

// apps/bgrep/walk/reorder_sink.blood:533
pub fn drain_frontier_into_coalesce(
    mut st: &mut WalkState,
    mut opts: &Options,
    mut max_coalesce: usize,
    mut max_free: usize,
) -> () {
    while (((*st).frontier).len() > 0) {
        let mut top: usize = (((*st).frontier).len() - 1);
        let mut dir_id: usize = ((((*st).frontier)[top]).dir_id as usize);
        let mut step: usize = ((((*st).frontier)[top]).step_idx as usize);
        if ((dir_id >= ((*st).dirs).len()) || !((((*st).dirs)[dir_id]).listed)) {
            break;
        };
        if !((((*st).dirs)[dir_id]).errors_emitted) {
            (((*st).dirs)[dir_id]).errors_emitted = true;
            if (((((*st).dirs)[dir_id]).walk_errors).len() > 0) {
                (*st).had_error = true;
                if !((*opts).no_messages) {
                    for bad in ((((*st).dirs)[dir_id]).walk_errors).iter().cloned() {
                        ((*st).coalesce_err).push(fmt_walk_err(&(bad)));
                    }
                };
                ((((*st).dirs)[dir_id]).walk_errors).clear();
            };
        };
        if (step >= ((((*st).dirs)[dir_id]).plan).len()) {
            (((*st).dirs)[dir_id]).plan = vec![];
            (((*st).dirs)[dir_id]).batches = vec![];
            (((*st).dirs)[dir_id]).batch_done = vec![];
            (((*st).dirs)[dir_id]).dir_rel = Vec::<u8>::new();
            (((*st).dirs)[dir_id]).dir_cstr = Vec::<u8>::new();
            ((*st).frontier).truncate(top);
            continue;
        };
        match ((((*st).dirs)[dir_id]).plan)[step] {
            PlanStep::SubDir {
                child_dir_id: child_dir_id,
            } => {
                (((*st).frontier)[top]).step_idx = ((step + 1) as u32);
                ((*st).frontier).push(FrontierFrame {
                    dir_id: child_dir_id,
                    step_idx: 0,
                });
            }
            PlanStep::Files {
                batch_idx: batch_idx,
            } => {
                let mut b_idx: usize = (batch_idx as usize);
                let mut has_chunk: bool =
                    matches!(((((*st).dirs)[dir_id]).batches)[b_idx], Some(_));
                let mut is_done: bool = ((((*st).dirs)[dir_id]).batch_done)[b_idx];
                if ((!(has_chunk) && !(is_done))
                    || (has_chunk && (((*st).coalesce_out).len() >= max_coalesce)))
                {
                    break;
                };
                if has_chunk {
                    if let Some(res) =
                        (take_batch_slot(&mut ((((*st).dirs)[dir_id]).batches), b_idx))
                    {
                        let mut bres: BatchResult = res.clone();
                        let mut ol: usize = (bres.out).len();
                        (*st).buffered_bytes = if ((*st).buffered_bytes >= ol) {
                            ((*st).buffered_bytes - ol)
                        } else {
                            0
                        };
                        append_batch_to_coalesce(&mut (*st), &mut (bres), &(*opts), max_free);
                    };
                };
                if is_done {
                    (((*st).frontier)[top]).step_idx = ((step + 1) as u32);
                } else {
                    break;
                };
            }
        };
    }
}

// apps/bgrep/walk/reorder_sink.blood:588
#[inline]
pub fn progressive_flush_threshold(
    mut flushes_done: usize,
    mut cap: usize,
    mut sink_mode: SinkMode,
) -> usize {
    if let SinkMode::Buffer = (sink_mode) {
        return cap;
    };
    let mut step: usize = if (flushes_done < 2) {
        1024
    } else if (flushes_done == 2) {
        8192
    } else if (flushes_done == 3) {
        65536
    } else {
        cap
    };
    if (step < cap) { step } else { cap }
}

// apps/bgrep/walk/reorder_sink.blood:594
pub fn should_take_flush(mut st: &WalkState, mut cfg: WalkRunCfg) -> bool {
    if (((*st).flushing || (*st).epipe) || ((*st).write_errno != 0)) {
        return false;
    };
    if (((*st).coalesce_err).len() > 0) {
        return true;
    };
    let mut out_len: usize = ((*st).coalesce_out).len();
    ((out_len > 0)
        && (((((*st).pending_units == 0) || (matches!(cfg.sink_mode, SinkMode::LineFlush)))
            || (out_len
                >= progressive_flush_threshold(
                    (*st).flushes_done,
                    cfg.caps.flush_bytes,
                    cfg.sink_mode,
                )))
            || (live_reorder_bytes(&(*st)) >= cfg.caps.soft_cap)))
}

// apps/bgrep/walk/reorder_sink.blood:606
pub fn claim_flush_and_wakes(
    mut st: &mut WalkState,
    mut opts: &Options,
    mut cfg: WalkRunCfg,
) -> FlushLease {
    if ((*st).epipe || ((*st).write_errno != 0)) {
        release_heap_digs(&mut (*st));
        ((*st).work_heap).clear();
        (*st).pending_units = 0;
        return FlushLease {
            took: false,
            out_chunk: Vec::<u8>::new(),
            err_chunk: vec![],
            wake_n: 0,
            close_wake: true,
        };
    };
    drain_frontier_into_coalesce(
        &mut (*st),
        &(*opts),
        (cfg.caps.flush_bytes * 2),
        cfg.max_free_bufs,
    );
    let mut took: bool = false;
    let mut out_chunk: Bytes = Vec::<u8>::new();
    let mut err_chunk: Vec<String> = vec![];
    if should_take_flush(&(*st), cfg) {
        (*st).flushing = true;
        (*st).flushes_done += 1;
        took = true;
        (*st).active_flush_bytes = ((*st).coalesce_out).len();
        let mut next_coal: Bytes = if (((*st).spare_out).capacity() > 0) {
            let mut sp: Bytes = (*st).spare_out.clone();
            (*st).spare_out = Vec::<u8>::new();
            (sp).clear();
            sp.clone()
        } else {
            Vec::<u8>::with_capacity(cfg.caps.flush_bytes)
        };
        out_chunk = (*st).coalesce_out.clone();
        (*st).coalesce_out = next_coal.clone();
        err_chunk = (*st).coalesce_err.clone();
        (*st).coalesce_err = vec![];
    };
    let mut close_wake: bool =
        ((((*st).pending_units == 0) || (*st).epipe) || ((*st).write_errno != 0));
    let mut wake_n: usize = 0;
    if !(close_wake) && ((*st).parked_waiters > 0) {
        let mut budget: usize = admissible_wake_budget(&mut (*st), cfg);
        if (budget > 0) {
            wake_n = budget;
            (*st).parked_waiters -= budget;
        };
    };
    FlushLease {
        took: took,
        out_chunk: out_chunk.clone(),
        err_chunk: err_chunk.clone(),
        wake_n: wake_n,
        close_wake: close_wake,
    }
}

// apps/bgrep/walk/reorder_sink.blood:641
pub fn run_flush_lease(
    mut initial: FlushLease,
    mut walk_mutex: &std_sync_Mutex<WalkState>,
    mut wake_ch: &std_sync_Channel<()>,
    mut captured_out: &std_sync_Mutex<Bytes>,
    mut tok: &std_tasks_CancelToken,
    mut opts: &Options,
    mut cfg: WalkRunCfg,
) -> () {
    if initial.close_wake {
        (*wake_ch).close();
    } else if (initial.wake_n > 0) {
        for _i in 0..initial.wake_n {
            let _ = (*wake_ch).try_send(());
        }
    };
    if !(initial.took) {
        return ();
    };
    let mut cur_out: Bytes = initial.out_chunk.clone();
    let mut cur_err: Vec<String> = initial.err_chunk.clone();
    {
        loop {
            for msg in (cur_err).iter().cloned() {
                std_sys_Stdio_eprintln(msg.to_owned());
            }
            (cur_err).clear();
            if ((cur_out).len() > 0) {
                if let SinkMode::Buffer = (cfg.sink_mode) {
                    let mut sl: &[u8] = (cur_out).as_slice();
                    (*captured_out).with(|dst| (*dst).extend_from_slice(sl));
                } else {
                    let mut werr: i32 = match (|| -> Result<_, Errno> {
                        Ok({
                            (std_os_write_raw_all(1, (cur_out).as_slice()))?;
                            0
                        })
                    })() {
                        Ok(value) => value,
                        Err(Errno { code: code }) => code,
                    };
                    if (werr != 0) {
                        (*walk_mutex).with(|st| {
                            if (werr == sys::EPIPE) {
                                (*st).epipe = true;
                            } else {
                                (*st).write_errno = werr;
                            };
                            (*st).flushing = false;
                            (*st).active_flush_bytes = 0;
                            release_heap_digs(&mut (*st));
                            ((*st).work_heap).clear();
                            (*st).pending_units = 0
                        });
                        (*tok).cancel();
                        (*wake_ch).close();
                        return ();
                    };
                };
            };
            (cur_out).clear();
            let mut ret_hold: Vec<Bytes> = vec![cur_out.clone()];
            let mut next: FlushLease = (*walk_mutex).with(|st| {
                let mut rb: Bytes = match (|| -> Result<_, NotFound> {
                    Ok({ ((ret_hold).pop().ok_or(NotFound {}))? })
                })() {
                    Ok(value) => value,
                    Err(NotFound {}) => Vec::<u8>::new(),
                };
                finish_flush_step_state(&mut (*st), &(*opts), cfg, rb.clone())
            });
            if next.close_wake {
                (*wake_ch).close();
            } else if (next.wake_n > 0) {
                for _i in 0..next.wake_n {
                    let _ = (*wake_ch).try_send(());
                }
            };
            if !(next.took) {
                return ();
            };
            cur_out = next.out_chunk.clone();
            cur_err = next.err_chunk.clone();
        }
    };
}

// apps/bgrep/walk/reorder_sink.blood:685
pub fn publish_dir_plan(
    mut st: &mut WalkState,
    mut dir_id: u32,
    mut dir_depth: u32,
    mut dir_rel: Bytes,
    mut dir_cstr: Bytes,
    mut rel_off: u32,
    mut ig: walk_DirIgnore,
    mut dir_ancestors: Vec<DevIno>,
    mut walk_errors: Vec<String>,
    mut subdirs: Vec<PendingChildDir>,
    mut batches: Vec<FileBatch>,
    mut total_steps: u32,
    mut inline_b0: Option<BatchResult>,
    mut consume_self: bool,
    mut opts: &Options,
    mut max_free: usize,
) -> () {
    if ((*st).epipe || ((*st).write_errno != 0)) {
        let _ = dir_rel.clone();
        let _ = dir_cstr.clone();
        let _ = ig.clone();
        let _ = dir_ancestors.clone();
        let _ = walk_errors.clone();
        let _ = subdirs.clone();
        let _ = batches.clone();
        let _ = inline_b0.clone();
        release_heap_digs(&mut (*st));
        ((*st).work_heap).clear();
        (*st).pending_units = 0;
        return ();
    };
    let mut d_idx: usize = (dir_id as usize);
    let mut n_steps: usize = (total_steps as usize);
    let mut s_vec: Vec<PendingChildDir> = subdirs.clone();
    let mut b_vec: Vec<FileBatch> = batches.clone();
    let mut has_inline_b0: bool = matches!(inline_b0, Some(_));
    let mut dig_id: usize = if ((s_vec).len() > 0) {
        bank_publish(&mut ((*st).dig_bank), ig.clone(), (s_vec).len())
    } else {
        let _ = ig.clone();
        0usize
    };
    let mut plan: Vec<PlanStep> = vec![PlanStep::Files { batch_idx: 0 }; n_steps];
    let mut batch_slots: Vec<Option<BatchResult>> =
        Vec::<Option<BatchResult>>::with_capacity((b_vec).len());
    let mut batch_done: Vec<bool> = Vec::<bool>::with_capacity((b_vec).len());
    for _bi in 0..(b_vec).len() {
        (batch_slots).push(None);
        (batch_done).push(false);
    }
    let mut p_lo: usize = (((*st).dirs)[d_idx]).dfs_lo;
    let mut p_hi: usize = (((*st).dirs)[d_idx]).dfs_hi;
    let mut p_span: usize = if (p_hi > p_lo) { (p_hi - p_lo) } else { 0 };
    let mut stride: usize = if (n_steps > 0) && (p_span >= (n_steps + 1)) {
        (p_span / (n_steps + 1))
    } else {
        0
    };
    let mut child_ids: Vec<u32> = Vec::<u32>::with_capacity((s_vec).len());
    for si in 0..(s_vec).len() {
        let mut cid: u32 = (((*st).dirs).len() as u32);
        let mut sp: u32 = ((s_vec)[si]).order_pos;
        let mut c_lo: usize = if (stride > 0) {
            (p_lo + (stride * (sp as usize)))
        } else {
            p_lo
        };
        let mut c_hi: usize = if (stride > 0) { (c_lo + stride) } else { p_hi };
        ((*st).dirs).push(new_dir_slot(dir_id, sp, c_lo, c_hi));
        (plan)[(sp as usize)] = PlanStep::SubDir { child_dir_id: cid };
        (child_ids).push(cid);
    }
    for bi in 0..(b_vec).len() {
        (plan)[(((b_vec)[bi]).order_pos as usize)] = PlanStep::Files {
            batch_idx: (bi as u32),
        };
    }
    (((*st).dirs)[d_idx]).dir_rel = dir_rel.clone();
    (((*st).dirs)[d_idx]).dir_cstr = dir_cstr.clone();
    (((*st).dirs)[d_idx]).rel_off = rel_off;
    (((*st).dirs)[d_idx]).walk_errors = walk_errors.clone();
    (((*st).dirs)[d_idx]).plan = plan.clone();
    (((*st).dirs)[d_idx]).batches = batch_slots.clone();
    (((*st).dirs)[d_idx]).batch_done = batch_done.clone();
    (((*st).dirs)[d_idx]).listed = true;
    if let Some(ib) = (inline_b0.clone()) {
        store_or_merge_dir_batch(&mut (*st), d_idx, 0, ib.clone(), true, &(*opts), max_free);
    };
    let mut queued_batches: usize = if has_inline_b0 && ((b_vec).len() > 0) {
        ((b_vec).len() - 1)
    } else {
        (b_vec).len()
    };
    (*st).pending_units += ((s_vec).len() + queued_batches);
    if consume_self && ((*st).pending_units > 0) {
        (*st).pending_units -= 1;
    };
    let mut pos: u32 = total_steps;
    while (pos > 0) {
        pos -= 1;
        let mut sr: usize = (s_vec).len();
        let mut br: usize = (b_vec).len();
        let mut key: usize = if (stride > 0) {
            (p_lo + (stride * (pos as usize)))
        } else {
            p_lo
        };
        if (sr > 0) && (((s_vec)[(sr - 1)]).order_pos == pos) {
            let mut cid: u32 = (child_ids)[(sr - 1)];
            if let Ok(sd) = ((s_vec).pop().ok_or(NotFound {})) {
                work_heap_push(
                    &mut ((*st).work_heap),
                    WorkItem::Dir {
                        value: DirTask {
                            dir_id: cid,
                            dfs_key: key,
                            depth: (dir_depth + 1),
                            rel: sd.rel.clone(),
                            path_cstr: sd.path_cstr.clone(),
                            rel_off: sd.rel_off,
                            inline_ok: false,
                            dig_id: dig_id,
                            ancestors: clone_dev_inos(&((dir_ancestors).as_slice())),
                        },
                    },
                );
            };
        } else if (br > 0) && (((b_vec)[(br - 1)]).order_pos == pos) {
            let mut b_idx: u32 = ((br - 1) as u32);
            if let Ok(pb) = ((b_vec).pop().ok_or(NotFound {})) {
                if !(has_inline_b0 && (b_idx == 0)) {
                    work_heap_push(
                        &mut ((*st).work_heap),
                        WorkItem::Files {
                            value: FileTask {
                                dir_id: dir_id,
                                dfs_key: key,
                                step_idx: pos,
                                batch_idx: b_idx,
                                at: 0,
                                names: pb.names.clone(),
                                spans: pb.spans.clone(),
                                reserved: 0,
                                deferred_huge: false,
                            },
                        },
                    );
                };
            };
        };
    }
}

// apps/bgrep/walk/reorder_sink.blood:775
pub fn take_worker_out_buf(mut walk_mutex: &std_sync_Mutex<WalkState>, mut quiet: bool) -> Bytes {
    if quiet {
        return Vec::<u8>::new();
    };
    (*walk_mutex).with(|st| {
        match (|| -> Result<_, NotFound> { Ok({ (((*st).free_bufs).pop().ok_or(NotFound {}))? }) })(
        ) {
            Ok(value) => value,
            Err(NotFound {}) => Vec::<u8>::new(),
        }
    })
}

// apps/bgrep/walk/reorder_sink.blood:783
pub fn finish_flush_step_state(
    mut st: &mut WalkState,
    mut opts: &Options,
    mut cfg: WalkRunCfg,
    mut recycled_out: Bytes,
) -> FlushLease {
    (*st).flushing = false;
    (*st).active_flush_bytes = 0;
    if (((*st).spare_out).capacity() == 0)
        && ((recycled_out).capacity() <= (cfg.caps.flush_bytes * 4))
    {
        (*st).spare_out = recycled_out.clone();
    };
    claim_flush_and_wakes(&mut (*st), &(*opts), cfg)
}

// apps/bgrep/walk/reorder_sink.blood:796
pub fn finish_batch_chunk_state(
    mut st: &mut WalkState,
    mut opts: &Options,
    mut cfg: WalkRunCfg,
    mut dir_id: u32,
    mut batch_idx: u32,
    mut batch: BatchResult,
    mut is_done: bool,
    mut release_resv: usize,
    mut continuation: Option<FileTask>,
) -> FlushLease {
    if (release_resv > 0) {
        (*st).in_flight_reserved = if ((*st).in_flight_reserved >= release_resv) {
            ((*st).in_flight_reserved - release_resv)
        } else {
            0
        };
    };
    if ((*st).epipe || ((*st).write_errno != 0)) {
        let _ = batch.clone();
        let _ = continuation.clone();
        release_heap_digs(&mut (*st));
        ((*st).work_heap).clear();
        (*st).pending_units = 0;
        return FlushLease {
            took: false,
            out_chunk: Vec::<u8>::new(),
            err_chunk: vec![],
            wake_n: 0,
            close_wake: true,
        };
    };
    if is_done {
        if ((*st).pending_units > 0) {
            (*st).pending_units -= 1;
        };
        let _ = continuation.clone();
    } else if let Some(next_ft) = (continuation.clone()) {
        work_heap_push(
            &mut ((*st).work_heap),
            WorkItem::Files {
                value: next_ft.clone(),
            },
        );
    };
    if (((((is_done || ((batch.out).len() > 0)) || ((batch.errs).len() > 0))
        || (batch.totals.searches > 0))
        || batch.matched)
        || batch.had_error)
    {
        store_or_merge_dir_batch(
            &mut (*st),
            (dir_id as usize),
            (batch_idx as usize),
            batch.clone(),
            is_done,
            &(*opts),
            cfg.max_free_bufs,
        );
    };
    claim_flush_and_wakes(&mut (*st), &(*opts), cfg)
}

// apps/bgrep/walk/reorder_sink.blood:823
pub fn post_batch_chunk(
    mut walk_mutex: &std_sync_Mutex<WalkState>,
    mut wake_ch: &std_sync_Channel<()>,
    mut captured_out: &std_sync_Mutex<Bytes>,
    mut tok: &std_tasks_CancelToken,
    mut opts: &Options,
    mut cfg: WalkRunCfg,
    mut dir_id: u32,
    mut batch_idx: u32,
    mut batch: BatchResult,
    mut is_done: bool,
    mut release_resv: usize,
    mut continuation: Option<FileTask>,
) -> () {
    let mut b_hold: Vec<BatchResult> = vec![batch.clone()];
    let mut c_hold: Vec<FileTask> = vec![];
    if let Some(cont) = (continuation.clone()) {
        (c_hold).push(cont.clone());
    };
    let mut lease: FlushLease = (*walk_mutex).with(|st| {
        let mut cont_opt: Option<FileTask> = match (|| -> Result<_, NotFound> {
            Ok({ Some(((c_hold).pop().ok_or(NotFound {}))?) })
        })() {
            Ok(value) => value,
            Err(NotFound {}) => None,
        };
        let Some(bres) = (((b_hold).pop().ok_or(NotFound {})).ok()) else {
            return claim_flush_and_wakes(&mut (*st), &(*opts), cfg);
        };
        finish_batch_chunk_state(
            &mut (*st),
            &(*opts),
            cfg,
            dir_id,
            batch_idx,
            bres,
            is_done,
            release_resv,
            cont_opt.clone(),
        )
    });
    run_flush_lease(
        lease.clone(),
        &(*walk_mutex),
        &(*wake_ch),
        &(*captured_out),
        &(*tok),
        &(*opts),
        cfg,
    );
}
