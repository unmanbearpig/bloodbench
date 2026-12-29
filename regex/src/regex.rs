// Ported from pkg/regex/regex.blood (Blood 0.0.19, MIT, Anomaly).
// pkg/regex/regex.blood:64
#[derive(Clone, Debug, PartialEq, Copy)]
pub enum Node {
    Take { mask: usize, to: usize },
    Fork { first: usize, second: usize },
    Ahead { mask: usize, to: usize, inv: bool },
    Match,
}

// pkg/regex/regex.blood:74
pub const MAX_NODES: usize = 16384;

// pkg/regex/regex.blood:79
pub const COMPILE_WORK_BUDGET: usize = 32768;

// pkg/regex/regex.blood:81
#[derive(Clone, Debug, PartialEq)]
pub struct Nfa {
    pub nodes: Vec<Node>,
    pub star_slots: Vec<usize>,
    pub over: bool,
}

// pkg/regex/regex.blood:83
pub fn nfa() -> Nfa {
    Nfa {
        nodes: Vec::<Node>::new(),
        star_slots: Vec::<usize>::new(),
        over: false,
    }
}

// pkg/regex/regex.blood:87
pub fn add(mut n: &mut Nfa, mut v: Node) -> usize {
    let mut id: usize = ((*n).nodes).len();
    if (id >= MAX_NODES) {
        (*n).over = true;
    } else {
        ((*n).nodes).push(v);
    };
    id
}

// pkg/regex/regex.blood:93
pub fn accept(mut n: &mut Nfa) -> usize {
    add(&mut (*n), Node::Match)
}

// pkg/regex/regex.blood:94
pub fn take(mut n: &mut Nfa, mut mask: usize, mut to: usize) -> usize {
    add(&mut (*n), Node::Take { mask: mask, to: to })
}

// pkg/regex/regex.blood:95
pub fn alt(mut n: &mut Nfa, mut first: usize, mut second: usize) -> usize {
    add(
        &mut (*n),
        Node::Fork {
            first: first,
            second: second,
        },
    )
}

// pkg/regex/regex.blood:99
pub fn ahead(mut n: &mut Nfa, mut mask: usize, mut to: usize) -> usize {
    add(
        &mut (*n),
        Node::Ahead {
            mask: mask,
            to: to,
            inv: false,
        },
    )
}

// pkg/regex/regex.blood:103
pub fn ahead_inv(mut n: &mut Nfa, mut mask: usize, mut to: usize) -> usize {
    add(
        &mut (*n),
        Node::Ahead {
            mask: mask,
            to: to,
            inv: true,
        },
    )
}

// pkg/regex/regex.blood:108
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct Repeat {
    pub head: usize,
    pub exit: usize,
}

// pkg/regex/regex.blood:110
pub fn open_repeat(mut n: &mut Nfa, mut exit: usize) -> Repeat {
    Repeat {
        head: alt(&mut (*n), exit, exit),
        exit: exit,
    }
}

// pkg/regex/regex.blood:114
pub fn close_repeat(mut n: &mut Nfa, mut r: Repeat, mut body: usize) -> usize {
    if ((*n).over || (r.head >= ((*n).nodes).len())) {
        return r.head;
    };
    ((*n).nodes)[r.head] = Node::Fork {
        first: body,
        second: r.exit,
    };
    r.head
}

// pkg/regex/regex.blood:124
pub fn star_shared(mut n: &mut Nfa, mut mask: usize, mut to: usize, mut lazy: bool) -> usize {
    if (((*n).star_slots).len() == 0) {
        (*n).star_slots = vec![0; 256];
    };
    let mut h: usize = (((mask).wrapping_mul(FNV_PRIME) ^ (to).wrapping_mul(FNV_BASIS))
        ^ (if lazy { 1usize } else { 0usize }));
    let mut slot: usize = ((h ^ (h >> 32)) & 255);
    let mut entry: usize = ((*n).star_slots)[slot];
    if (entry != 0) && (entry <= ((*n).nodes).len()) {
        let mut id: usize = (entry - 1);
        if let Node::Fork {
            first: first,
            second: second,
        } = (((*n).nodes)[id])
        {
            let (loop_id, exit_id) = if lazy {
                (second, first)
            } else {
                (first, second)
            };
            if (exit_id == to) && (loop_id < ((*n).nodes).len()) {
                if let Node::Take { mask: tm, to: tt } = (((*n).nodes)[loop_id])
                    && (tm == mask)
                    && (tt == id)
                {
                    return id;
                };
            };
        };
    };
    let mut r: Repeat = open_repeat(&mut (*n), to);
    let mut body: usize = take(&mut (*n), mask, r.head);
    let mut id: usize = if lazy {
        close_repeat_lazy(&mut (*n), r, body)
    } else {
        close_repeat(&mut (*n), r, body)
    };
    if (id < ((*n).nodes).len()) {
        ((*n).star_slots)[slot] = (id + 1);
    };
    id
}

// pkg/regex/regex.blood:149
pub fn star(mut n: &mut Nfa, mut mask: usize, mut to: usize) -> usize {
    star_shared(&mut (*n), mask, to, false)
}

// pkg/regex/regex.blood:154
pub fn possessive(
    mut n: &mut Nfa,
    mut mask: usize,
    mut min: usize,
    mut max: usize,
    mut to: usize,
) -> usize {
    let mut exit: usize = ahead_inv(&mut (*n), (mask ^ usize::MAX), to);
    let mut p: usize = to;
    if (max == usize::MAX) {
        p = star(&mut (*n), mask, exit);
    } else {
        for _i in min..max {
            let mut more: usize = take(&mut (*n), mask, p);
            p = alt(&mut (*n), more, exit);
        }
    };
    for _i in 0..min {
        p = take(&mut (*n), mask, p);
    }
    p
}

// pkg/regex/regex.blood:165
#[derive(Clone, Debug, PartialEq)]
pub struct Table {
    pub states: usize,
    pub stride: usize,
    pub columns: Vec<u8>,
    pub edges: Vec<u16>,
}

// pkg/regex/regex.blood:167
pub fn edge(mut t: &Table, mut state: usize, mut symbol: usize) -> usize {
    (((*t).edges)[((state * (*t).stride) + (((*t).columns)[symbol] as usize))] as usize)
}

// pkg/regex/regex.blood:171
#[derive(Clone, Debug, PartialEq)]
pub enum Build {
    Ready { table: Table },
    Refused { reason: String },
}

// pkg/regex/regex.blood:173
pub fn numbers(mut n: usize, mut value: usize) -> Vec<usize> {
    vec![value; n]
}

// pkg/regex/regex.blood:175
pub fn same_list(mut a: &Vec<usize>, mut b: &Vec<usize>) -> bool {
    let mut same: bool = ((*a).len() == (*b).len());
    if same {
        for i in 0..(*a).len() {
            if ((*a)[i] != (*b)[i]) {
                same = false;
                break;
            };
        }
    };
    same
}

// pkg/regex/regex.blood:181
pub fn list_hash(mut list: &Vec<usize>) -> usize {
    let mut h: usize = FNV_BASIS;
    for i in 0..(*list).len() {
        h = (h ^ (*list)[i]).wrapping_mul(FNV_PRIME);
    }
    h
}

// pkg/regex/regex.blood:188
pub fn index_seed(mut states: &Vec<Vec<usize>>, mut index: &mut Vec<usize>) -> () {
    let mut cap: usize = (*index).len();
    if ((cap == 0) || ((cap & (cap - 1)) != 0)) {
        return ();
    };
    let mut mask: usize = (cap - 1);
    for i in 0..(*states).len() {
        let mut slot: usize = (list_hash(&((*states)[i])) & mask);
        for _step in 0..cap {
            if ((*index)[slot] == 0) {
                (*index)[slot] = (i + 1);
                break;
            };
            slot = ((slot + 1) & mask);
        }
    }
}

// pkg/regex/regex.blood:206
pub fn index_ensure(mut states: &Vec<Vec<usize>>, mut index: &mut Vec<usize>) -> () {
    let mut cap: usize = (*index).len();
    if (cap > 0) && ((cap & (cap - 1)) == 0) && (((*states).len() * 2) < cap) {
        return ();
    };
    let mut need: usize = (((*states).len() * 2) + 1);
    let mut next_cap: usize = 64;
    while (next_cap < need) {
        next_cap = (next_cap * 2);
    }
    (*index) = vec![0; next_cap];
    index_seed(&(*states), &mut (*index));
}

// pkg/regex/regex.blood:217
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct InternSlot {
    pub found: bool,
    pub val: usize,
}

// pkg/regex/regex.blood:221
pub fn intern_probe(
    mut states: &Vec<Vec<usize>>,
    mut index: &Vec<usize>,
    mut list: &Vec<usize>,
    mut hash: usize,
) -> InternSlot {
    let mut cap: usize = (*index).len();
    if ((cap == 0) || ((cap & (cap - 1)) != 0)) {
        return InternSlot {
            found: false,
            val: cap,
        };
    };
    let mut mask: usize = (cap - 1);
    let mut slot: usize = (hash & mask);
    for _step in 0..cap {
        let mut at: usize = (*index)[slot];
        if (at == 0) {
            return InternSlot {
                found: false,
                val: slot,
            };
        };
        if ((at - 1) < (*states).len()) && same_list(&((*states)[(at - 1)]), &(*list)) {
            return InternSlot {
                found: true,
                val: (at - 1),
            };
        };
        slot = ((slot + 1) & mask);
    }
    InternSlot {
        found: false,
        val: cap,
    }
}

// pkg/regex/regex.blood:237
pub fn intern_find(
    mut states: &Vec<Vec<usize>>,
    mut index: &mut Vec<usize>,
    mut list: &Vec<usize>,
) -> InternSlot {
    index_ensure(&(*states), &mut (*index));
    let mut h: usize = list_hash(&(*list));
    let mut p: InternSlot = intern_probe(&(*states), &(*index), &(*list), h);
    if (p.found || (p.val < (*index).len())) {
        return p;
    };
    let mut need: usize = (((*states).len() * 2) + 1);
    let mut next_cap: usize = 64;
    while (next_cap < need) {
        next_cap = (next_cap * 2);
    }
    (*index) = vec![0; next_cap];
    index_seed(&(*states), &mut (*index));
    intern_probe(&(*states), &(*index), &(*list), h)
}

// pkg/regex/regex.blood:254
pub fn intern_cloned(
    mut states: &mut Vec<Vec<usize>>,
    mut index: &mut Vec<usize>,
    mut list: &Vec<usize>,
) -> usize {
    let mut p: InternSlot = intern_find(&(*states), &mut (*index), &(*list));
    if p.found {
        return p.val;
    };
    let mut id: usize = (*states).len();
    (*states).push((*list).clone());
    if (p.val < (*index).len()) {
        (*index)[p.val] = (id + 1);
    };
    id
}

// pkg/regex/regex.blood:263
pub fn intern(
    mut states: &mut Vec<Vec<usize>>,
    mut index: &mut Vec<usize>,
    mut list: Vec<usize>,
) -> usize {
    let mut p: InternSlot = intern_find(&(*states), &mut (*index), &(list));
    if p.found {
        return p.val;
    };
    let mut id: usize = (*states).len();
    (*states).push(list.clone());
    if (p.val < (*index).len()) {
        (*index)[p.val] = (id + 1);
    };
    id
}

// pkg/regex/regex.blood:277
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct Step {
    pub save: usize,
    pub visits: usize,
}

// pkg/regex/regex.blood:279
pub fn step(
    mut n: &Nfa,
    mut threads: &Vec<usize>,
    mut k: usize,
    mut eof: usize,
    mut next: &mut Vec<usize>,
    mut seen: &mut Vec<usize>,
    mut queued: &mut Vec<usize>,
    mut _gen: usize,
) -> Step {
    let mut stack: Vec<usize> = Vec::<usize>::new();
    let mut visits: usize = 0;
    for i in 0..(*threads).len() {
        (stack).push((*threads)[(((*threads).len() - 1) - i)]);
    }
    {
        loop {
            if ((stack).len() == 0) {
                break Step {
                    save: 0,
                    visits: visits,
                };
            };
            let mut pc: usize = (stack).pop().expect("nonempty buffer");
            if ((*seen)[pc] != _gen) {
                (*seen)[pc] = _gen;
                visits = (visits + 1);
                match ((*n).nodes)[pc] {
                    Node::Match => {
                        break Step {
                            save: 1,
                            visits: visits,
                        };
                    }
                    Node::Fork {
                        first: first,
                        second: second,
                    } => {
                        (stack).push(second);
                        (stack).push(first);
                    }
                    Node::Ahead {
                        mask: mask,
                        to: to,
                        inv: _,
                    } => {
                        if (((mask >> k) & 1) != 0) {
                            (stack).push(to);
                        };
                    }
                    Node::Take { mask: mask, to: to } => {
                        if (k != eof) && (((mask >> k) & 1) != 0) && ((*queued)[to] != _gen) {
                            (*queued)[to] = _gen;
                            (*next).push(to);
                        };
                    }
                };
            };
            continue;
        }
    }
}

// pkg/regex/regex.blood:306
pub fn compile(mut n: &Nfa, mut root: usize, mut representatives: &str) -> Build {
    let mut alphabet: Vec<u32> = Vec::<u32>::new();
    let mut at: usize = 0;
    for _i in 0..(*representatives).len() {
        if (at == (*representatives).len()) {
            break;
        };
        (alphabet).push((representatives).scalar_at(at));
        at = (at + std_text_scalar_len((representatives).as_bytes()[at]));
    }
    let mut classes: usize = ((alphabet).len() + 1);
    let mut why: String = check_input(&(*n), root, classes);
    if (why.len() > 0) {
        Build::Refused {
            reason: why.to_owned(),
        }
    } else {
        subsets(&(*n), root, classes, &(alphabet))
    }
}

// pkg/regex/regex.blood:319
pub fn check_input(mut n: &Nfa, mut root: usize, mut classes: usize) -> String {
    let mut why: String = node_over(&(*n));
    let mut nodes: usize = ((*n).nodes).len();
    if (why.len() > 0) {
        ();
    } else if ((classes < 2) || (classes > 64)) {
        why = "class count ".to_owned();
        regex_decimal(&mut (why), classes);
        (why).push_str(" outside 2..64 including EOF");
    } else if (root >= nodes) {
        why = "root outside NFA".to_owned();
    } else {
        for pc in 0..nodes {
            let mut ok: bool = match ((*n).nodes)[pc] {
                Node::Match => true,
                Node::Fork {
                    first: first,
                    second: second,
                } => ((first < nodes) && (second < nodes)),
                Node::Ahead {
                    mask: _,
                    to: to,
                    inv: _,
                } => (to < nodes),
                Node::Take { mask: _, to: to } => (to < nodes),
            };
            if !(ok) {
                why = "invalid continuation at node ".to_owned();
                regex_decimal(&mut (why), pc);
                break;
            };
        }
    };
    why.to_owned()
}

// pkg/regex/regex.blood:331
pub fn subsets(mut n: &Nfa, mut root: usize, mut classes: usize, mut alphabet: &Vec<u32>) -> Build {
    let mut nodes: usize = ((*n).nodes).len();
    let mut states: Vec<Vec<usize>> = vec![Vec::<usize>::new()];
    (states).push(vec![root]);
    let mut seen: Vec<usize> = numbers(nodes, 0);
    let mut queued: Vec<usize> = numbers(nodes, 0);
    let mut edges: Vec<u16> = Vec::<u16>::new();
    let mut columns: Vec<u8> = Vec::<u8>::new();
    let mut index: Vec<usize> = vec![0; 512];
    index_seed(&(states), &mut (index));
    for k in 0..classes {
        (columns).push((k as u8));
        (edges).push(0);
    }
    let mut spent: usize = 0;
    let mut blow: bool = false;
    let mut refused: bool = {
        let mut s: usize = 1;
        loop {
            if (s >= (states).len()) {
                break false;
            };
            for k in 0..classes {
                let mut next: Vec<usize> = Vec::<usize>::new();
                let mut st: Step = step(
                    &(*n),
                    &((states)[s]),
                    k,
                    (classes - 1),
                    &mut (next),
                    &mut (seen),
                    &mut (queued),
                    ((s * classes) + k),
                );
                spent = (spent + st.visits);
                if (spent > COMPILE_WORK_BUDGET) {
                    blow = true;
                    break;
                };
                let mut id: usize = intern(&mut (states), &mut (index), next.clone());
                if (id >= 256) {
                    break;
                };
                (edges).push((((id * 2) + st.save) as u16));
            }
            if (blow || ((states).len() > 256)) {
                break true;
            };
            {
                (s) = (s + 1);
                continue;
            };
        }
    };
    if blow {
        Build::Refused {
            reason: "the pattern asks for more compile work than the budget allows".to_owned(),
        }
    } else if refused {
        Build::Refused {
            reason: "257 ordered subsets exceed the limit of 256".to_owned(),
        }
    } else {
        finish(
            &(Table {
                states: (states).len(),
                stride: classes,
                columns: columns.clone(),
                edges: edges.clone(),
            }),
            &(*alphabet),
        )
    }
}

// pkg/regex/regex.blood:364
pub fn equivalent(mut t: &Table, mut a: usize, mut b: usize, mut groups: &Vec<usize>) -> bool {
    let mut ok: bool = 'done: {
        for k in 0..(*t).stride {
            let mut x: usize = edge(&(*t), a, k);
            let mut y: usize = edge(&(*t), b, k);
            if (((x & 1) != (y & 1)) || ((*groups)[(x >> 1)] != (*groups)[(y >> 1)])) {
                break 'done false;
            };
        }
        { true }
    };
    ok
}

// pkg/regex/regex.blood:371
pub fn same_column(
    mut t: &Table,
    mut groups: &Vec<usize>,
    mut reps: &Vec<usize>,
    mut a: usize,
    mut b: usize,
) -> bool {
    let mut ok: bool = 'done: {
        for i in 0..(*reps).len() {
            let mut s: usize = (*reps)[i];
            let mut x: usize = edge(&(*t), s, a);
            let mut y: usize = edge(&(*t), s, b);
            if (((x & 1) != (y & 1)) || ((*groups)[(x >> 1)] != (*groups)[(y >> 1)])) {
                break 'done false;
            };
        }
        { true }
    };
    ok
}

// pkg/regex/regex.blood:379
pub fn compact(mut t: &Table) -> Table {
    let mut groups: Vec<usize> = numbers((*t).states, 1);
    (groups)[0] = 0;
    let mut reps: Vec<usize> = Vec::<usize>::new();
    (reps).reserve((*t).states);
    let mut next: Vec<usize> = Vec::<usize>::new();
    (next).reserve((*t).states);
    for _round in 0..(*t).states {
        (reps).clear();
        (reps).push(0);
        (next).clear();
        (next).push(0);
        for s in 1..(*t).states {
            let mut id: usize = (reps).len();
            for j in 1..(reps).len() {
                if equivalent(&(*t), s, (reps)[j], &(groups)) {
                    id = j;
                    break;
                };
            }
            if (id == (reps).len()) {
                (reps).push(s);
            };
            (next).push(id);
        }
        let mut done: bool = same_list(&(groups), &(next));
        for s in 0..(*t).states {
            (groups)[s] = (next)[s];
        }
        if done {
            break;
        };
    }
    let mut columns: Vec<u8> = Vec::<u8>::new();
    (columns).reserve((*t).stride);
    let mut keys: Vec<usize> = Vec::<usize>::new();
    (keys).reserve((*t).stride);
    for k in 0..(*t).stride {
        let mut id: usize = (keys).len();
        for j in 0..(keys).len() {
            if same_column(&(*t), &(groups), &(reps), k, (keys)[j]) {
                id = j;
                break;
            };
        }
        if (id == (keys).len()) {
            (keys).push(k);
        };
        (columns).push((id as u8));
    }
    let mut edges: Vec<u16> = Vec::<u16>::new();
    (edges).reserve(((reps).len() * (keys).len()));
    for i in 0..(reps).len() {
        for j in 0..(keys).len() {
            let mut e: usize = edge(&(*t), (reps)[i], (keys)[j]);
            (edges).push(((((groups)[(e >> 1)] * 2) + (e & 1)) as u16));
        }
    }
    Table {
        states: (reps).len(),
        stride: (keys).len(),
        columns: columns.clone(),
        edges: edges.clone(),
    }
}

// pkg/regex/regex.blood:412
pub fn node_over(mut n: &Nfa) -> String {
    let mut why: String = "".to_owned();
    if (*n).over {
        why = "the pattern needs more than ".to_owned();
        regex_decimal(&mut (why), MAX_NODES);
        (why).push_str(" NFA nodes");
    };
    why.to_owned()
}

// pkg/regex/regex.blood:419
pub fn regex_decimal(mut out: &mut String, mut value: usize) -> () {
    let mut digits: Vec<u32> = Vec::<u32>::new();
    let mut v: usize = value;
    for _i in 0..20 {
        (digits).push(((48 + (v % 10)) as u32));
        v = (v / 10);
        if (v == 0) {
            break;
        };
    }
    for i in 0..(digits).len() {
        (out).push_str(&(std_text_from_scalar((digits)[(((digits).len() - 1) - i)])));
    }
}

// pkg/regex/regex.blood:429
pub fn uncovered(mut t: &Table, mut alphabet: &Vec<u32>) -> String {
    let mut queue: Vec<usize> = vec![1];
    let mut via = vec![PathEdge {
        parent: 0,
        symbol: 0,
    }];
    let mut seen: Vec<usize> = numbers((*t).states, 0);
    let mut eof: usize = (((*t).columns).len() - 1);
    let mut why: String = "".to_owned();
    for i in 0..((*t).states + 1) {
        if (i >= (queue).len()) {
            break;
        };
        let mut s: usize = (queue)[i];
        for k in 0..(eof + 1) {
            let mut e: usize = edge(&(*t), s, k);
            let mut to: usize = (e >> 1);
            if ((i == 0) || ((e & 1) == 0)) && ((i > 0) || (k != eof)) {
                if ((to == 0) || ((seen)[to] == 0)) {
                    (via).push(PathEdge {
                        parent: i,
                        symbol: k,
                    });
                    if (to == 0) {
                        let mut path = reverse_path(&(via), 0, ((via).len() - 1));
                        let mut word = "".to_owned();
                        why = "uncovered class path:".to_owned();
                        for j in 0..(path).len() {
                            let mut sym = (path)[(((path).len() - 1) - j)];
                            (why).push_str(" ");
                            if (sym == eof) {
                                (why).push_str("EOF");
                            } else {
                                regex_decimal(&mut (why), sym);
                                (word).push_str(&(std_text_from_scalar((*alphabet)[sym])));
                            };
                        }
                        (why).push_str("; input: ");
                        (why).push_str(&(word));
                        break;
                    };
                    (seen)[to] = 1;
                    (queue).push(to);
                };
            };
        }
        if (why.len() > 0) {
            break;
        };
    }
    why.to_owned()
}

// pkg/regex/regex.blood:464
pub fn transitions(mut t: &Table, mut input: &Vec<u8>) -> usize {
    let mut steps: usize = 0;
    {
        let mut start: usize = 0;
        loop {
            if (start >= (*input).len()) {
                break;
            };
            let mut end: usize = {
                let mut s: usize = 1;
                let mut p: usize = start;
                let mut saved: usize = start;
                loop {
                    let mut k: usize = if (p == (*input).len()) {
                        (((*t).columns).len() - 1)
                    } else {
                        ((*input)[p] as usize)
                    };
                    let mut e: usize = edge(&(*t), s, k);
                    steps = (steps + 1);
                    let mut last: usize = if ((e & 1) == 1) { p } else { saved };
                    if (e < 2) {
                        break last;
                    };
                    {
                        (s, p, saved) = ((e >> 1), (p + 1), last);
                        continue;
                    };
                }
            };
            if (end <= start) {
                steps = usize::MAX;
                break;
            };
            {
                (start) = (end);
                continue;
            };
        }
    };
    steps
}

// pkg/regex/regex.blood:479
pub fn finish(mut raw: &Table, mut alphabet: &Vec<u32>) -> Build {
    let mut table: Table = compact(&(*raw));
    let mut hole: String = uncovered(&(table), &(*alphabet));
    if (hole.len() > 0) {
        Build::Refused {
            reason: hole.to_owned(),
        }
    } else {
        let mut why: String = work_check(&(table), &(*alphabet));
        if (why.len() == 0) {
            Build::Ready {
                table: table.clone(),
            }
        } else {
            Build::Refused {
                reason: why.to_owned(),
            }
        }
    }
}

// pkg/regex/regex.blood:489
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct PathEdge {
    pub parent: usize,
    pub symbol: usize,
}

// pkg/regex/regex.blood:491
pub fn reverse_path(mut via: &Vec<PathEdge>, mut start: usize, mut end: usize) -> Vec<usize> {
    let mut word = Vec::<usize>::new();
    {
        let mut s: usize = end;
        loop {
            if ((s == start) || (((*via)[s]).parent == usize::MAX)) {
                break;
            };
            (word).push(((*via)[s]).symbol);
            {
                (s) = (((*via)[s]).parent);
                continue;
            };
        }
    };
    word.clone()
}

// pkg/regex/regex.blood:502
pub fn paths(mut t: &Table, mut start: usize, mut without_save: bool) -> Vec<PathEdge> {
    let mut via = vec![
        PathEdge {
            parent: usize::MAX,
            symbol: 0
        };
        (*t).states
    ];
    let mut queue: Vec<usize> = vec![start];
    let mut seen: Vec<usize> = numbers((*t).states, 0);
    (seen)[start] = 1;
    for i in 0..(*t).states {
        if (i >= (queue).len()) {
            break;
        };
        let mut s: usize = (queue)[i];
        for k in 0..(((*t).columns).len() - 1) {
            let mut e: usize = edge(&(*t), s, k);
            let mut to: usize = (e >> 1);
            if (to != 0) && (!(without_save) || ((e & 1) == 0)) {
                if ((seen)[to] == 0) {
                    (via)[to] = PathEdge {
                        parent: s,
                        symbol: k,
                    };
                    (queue).push(to);
                    (seen)[to] = 1;
                };
            };
        }
    }
    via.clone()
}

// pkg/regex/regex.blood:525
pub fn work_check(mut t: &Table, mut alphabet: &Vec<u32>) -> String {
    let mut widths: Vec<usize> = Vec::<usize>::new();
    (widths).reserve((*alphabet).len());
    for i in 0..(*alphabet).len() {
        (widths).push((std_text_from_scalar((*alphabet)[i])).len());
    }
    let mut prefixes = paths(&(*t), 1, false);
    let mut why: String = "".to_owned();
    let mut backs = vec![Vec::<PathEdge>::new()];
    for s in 1..(*t).states {
        (backs).push(paths(&(*t), s, true));
    }
    for s in 1..(*t).states {
        for k in 0..(((*t).columns).len() - 1) {
            let mut e: usize = edge(&(*t), s, k);
            let mut to: usize = (e >> 1);
            if ((to == 0) || ((e & 1) != 0)) {
                continue;
            };
            let mut back = reverse_path(&((backs)[to]), to, s);
            if (to != s) && ((back).len() == 0) {
                continue;
            };
            let mut prefix = reverse_path(&(prefixes), 1, s);
            let mut run = Vec::<u8>::new();
            for j in 0..(prefix).len() {
                (run).push(((prefix)[(((prefix).len() - 1) - j)] as u8));
            }
            for _r in 0..64 {
                (run).push((k as u8));
                for j in 0..(back).len() {
                    (run).push(((back)[(((back).len() - 1) - j)] as u8));
                }
            }
            let mut run_bytes: usize = 0;
            for i in 0..(run).len() {
                run_bytes = (run_bytes + (widths)[((run)[i] as usize)]);
            }
            for tail in 0..((*t).columns).len() {
                let mut bytes: usize = run_bytes;
                let mut has_tail: bool = ((tail + 1) < ((*t).columns).len());
                if has_tail {
                    (run).push((tail as u8));
                    bytes = (bytes + (widths)[tail]);
                };
                let mut steps: usize = transitions(&(*t), &(run));
                if has_tail {
                    (run).pop().expect("nonempty buffer");
                    ();
                };
                if (steps > (4 * bytes)) {
                    why = "work limit: ".to_owned();
                    regex_decimal(&mut (why), steps);
                    (why).push_str(" transitions / ");
                    regex_decimal(&mut (why), bytes);
                    (why).push_str(" bytes exceeds 4 per byte; cycle at state ");
                    regex_decimal(&mut (why), s);
                    break;
                };
            }
            if (why.len() > 0) {
                break;
            };
        }
        if (why.len() > 0) {
            break;
        };
    }
    why.to_owned()
}

// pkg/regex/regex.blood:563
#[derive(Clone, Debug, PartialEq)]
pub struct Alphabet {
    pub ascii: [u8; 128],
    pub pages: Vec<u16>,
    pub cells: Vec<u8>,
    pub raw_ill: bool,
}

// pkg/regex/regex.blood:565
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct Run {
    pub lo: usize,
    pub hi: usize,
}

// pkg/regex/regex.blood:569
#[derive(Clone, Debug, PartialEq, Copy)]
pub struct Edge {
    pub raw: u16,
}

// pkg/regex/regex.blood:570
pub fn Edge_next(mut e: Edge) -> usize {
    ((e.raw as usize) & 0xff00)
}

// pkg/regex/regex.blood:571
pub fn Edge_saves(mut e: Edge) -> bool {
    ((e.raw & 1u16) != 0u16)
}

// pkg/regex/regex.blood:572
pub fn Edge_runs(mut e: Edge) -> bool {
    ((e.raw & 2u16) != 0u16)
}

// pkg/regex/regex.blood:574
#[derive(Clone, Debug, PartialEq)]
pub struct Scanner {
    pub first: [u16; 128],
    pub eof: usize,
    pub edges: Vec<Edge>,
    pub pages: Vec<u16>,
    pub cells: Vec<u8>,
    pub runs: Vec<Run>,
}

// pkg/regex/regex.blood:583
#[derive(Clone, Debug, PartialEq, Copy)]
pub enum Cut {
    At { end: usize },
    Pending,
}

// pkg/regex/regex.blood:588
pub fn Scanner_empty() -> Scanner {
    let mut s = Scanner {
        first: [0u16; 128],
        eof: 128,
        edges: vec![Edge { raw: 0u16 }; 512],
        pages: Vec::<u16>::new(),
        cells: vec![0u8],
        runs: vec![Run { lo: 0, hi: 0 }; 2],
    };
    assert!(scanner_tables_valid(&(s)));
    s.clone()
}

// pkg/regex/regex.blood:603
pub fn Scanner_from_tables(
    mut first: [u16; 128],
    mut eof: usize,
    mut edges: Vec<Edge>,
    mut pages: Vec<u16>,
    mut cells: Vec<u8>,
    mut runs: Vec<Run>,
) -> Option<Scanner> {
    let mut s = Scanner {
        first: first,
        eof: eof,
        edges: edges.clone(),
        pages: pages.clone(),
        cells: cells.clone(),
        runs: runs.clone(),
    };
    if scanner_tables_valid(&(s)) {
        Some(s.clone())
    } else {
        None
    }
}

// pkg/regex/regex.blood:615
pub fn scanner_tables_valid(mut s: &Scanner) -> bool {
    let mut edge_cnt: usize = ((*s).edges).len();
    let mut page_cnt: usize = ((*s).pages).len();
    let mut cell_cnt: usize = ((*s).cells).len();
    let mut run_cnt: usize = ((*s).runs).len();
    if (((((((*s).eof < 128) || ((*s).eof >= 256)) || (edge_cnt < 512)) || (edge_cnt > 65536))
        || ((edge_cnt & 255) != 0))
        || (run_cnt != (edge_cnt >> 8)))
    {
        return false;
    };
    if !(((page_cnt == 0) && (cell_cnt >= 1)) || (page_cnt == 4352)) {
        return false;
    };
    for b in 0..128 {
        let mut f = (((*s).first)[b] as usize);
        if (((f & 255) != 0) || (f >= edge_cnt)) {
            return false;
        };
    }
    let mut ones: usize = 0x0101010101010101;
    for i in 0..run_cnt {
        let mut r = ((*s).runs)[i];
        let mut lo = (r.lo & 255);
        let mut hi = (r.hi & 255);
        if ((((lo > hi) || (hi >= 128)) || (r.lo != (lo * ones))) || (r.hi != (hi * ones))) {
            return false;
        };
        let mut row = (i << 8);
        let mut marked = false;
        for key in 0..256 {
            let mut e = ((*s).edges)[(row + key)];
            if (((e.raw & 0x00fc) != 0) || (Edge_next(e) >= edge_cnt)) {
                return false;
            };
            if Edge_runs(e) {
                if ((key < lo) || (key > hi)) {
                    return false;
                };
                marked = true;
            };
        }
        if marked {
            let mut save = Edge_saves(((*s).edges)[(row + lo)]);
            for key in lo..=hi {
                let mut e = ((*s).edges)[(row + key)];
                if ((Edge_next(e) != row) || (Edge_saves(e) != save)) {
                    return false;
                };
            }
        };
    }
    for i in 0..page_cnt {
        if ((((((*s).pages)[i] as usize) << 8) + 256) > cell_cnt) {
            return false;
        };
    }
    for i in 0..cell_cnt {
        if (((*s).cells)[i] >= 128u8) {
            return false;
        };
    }
    true
}

// pkg/regex/regex.blood:670
pub fn reader_tables_valid(mut t: &Table, mut alphabet: &Alphabet) -> bool {
    let mut col_cnt: usize = ((*t).columns).len();
    if (((((*t).stride < 1) || (col_cnt < 1)) || ((*t).states < 2)) || ((*t).states > 256)) {
        return false;
    };
    if (((((*t).edges).len() / (*t).states) != (*t).stride)
        || ((((*t).edges).len() % (*t).states) != 0))
    {
        return false;
    };
    for i in 0..((*t).edges).len() {
        if (((((*t).edges)[i] as usize) >> 1) >= (*t).states) {
            return false;
        };
    }
    for k in 0..col_cnt {
        if ((((*t).columns)[k] as usize) >= (*t).stride) {
            return false;
        };
    }
    if ((((*t).columns)[(col_cnt - 1)] as usize) >= 128) {
        return false;
    };
    for b in 0..128 {
        if ((((*alphabet).ascii)[b] as usize) >= col_cnt) {
            return false;
        };
    }
    let mut page_cnt: usize = ((*alphabet).pages).len();
    let mut cell_cnt: usize = ((*alphabet).cells).len();
    if !(((page_cnt == 0) && (cell_cnt >= 1)) || (page_cnt == 4352)) {
        return false;
    };
    for i in 0..page_cnt {
        if ((((((*alphabet).pages)[i] as usize) << 8) + 256) > cell_cnt) {
            return false;
        };
    }
    for i in 0..cell_cnt {
        let mut raw = (((*alphabet).cells)[i] as usize);
        if ((raw >= col_cnt) || (((*t).columns)[raw] >= 128u8)) {
            return false;
        };
    }
    true
}

// pkg/regex/regex.blood:706
pub fn reader(mut t: &Table, mut alphabet: &Alphabet) -> Scanner {
    assert!(reader_tables_valid(&(*t), &(*alphabet)));
    let mut a: Alphabet = (*alphabet).clone();
    for i in 0..128 {
        (a.ascii)[i] = ((*t).columns)[(((*alphabet).ascii)[i] as usize)];
    }
    for i in 0..(a.cells).len() {
        (a.cells)[i] = ((*t).columns)[(((*alphabet).cells)[i] as usize)];
    }
    let mut runs: Vec<Run> = Vec::<Run>::new();
    let mut edges: Vec<Edge> = Vec::<Edge>::new();
    for state in 0..(*t).states {
        let mut low: usize = 0;
        let mut length: usize = 0;
        let mut count: usize = 0;
        let mut prior: usize = 0;
        for b in 0..128 {
            let mut e: usize = edge(&(*t), state, (((*alphabet).ascii)[b] as usize));
            count = if ((e >> 1) != state) {
                0
            } else if (e != prior) {
                1
            } else {
                (count + 1)
            };
            if (count > 0) && (count >= length) {
                low = ((b + 1) - count);
                length = count;
            };
            prior = e;
        }
        let mut ones: usize = 0x0101010101010101;
        (runs).push(Run {
            lo: (low * ones),
            hi: ((low + (if (length == 0) { 0 } else { (length - 1) })) * ones),
        });
        for key in 0..256 {
            let mut col: usize = if (key < 128) {
                ((a.ascii)[key] as usize)
            } else {
                (key - 128)
            };
            let mut e: usize = if (col < (*t).stride) {
                (((*t).edges)[((state * (*t).stride) + col)] as usize)
            } else {
                0
            };
            let mut fast: usize = if (key < 128) && (key >= low) && (key < (low + length)) {
                2
            } else {
                0
            };
            (edges).push(Edge {
                raw: (((((e >> 1) << 8) | (e & 1)) | fast) as u16),
            });
        }
    }
    let mut first: [u16; 128] = [0u16; 128];
    for b in 0..128 {
        (first)[b] = (Edge_next((edges)[(256 + b)]) as u16);
    }
    let mut eof: usize = (128 + (((*t).columns)[(((*t).columns).len() - 1)] as usize));
    let Alphabet {
        ascii: _,
        pages: pages,
        cells: cells,
        ..
    } = a.clone();
    let mut s = Scanner {
        first: first,
        eof: eof,
        edges: edges.clone(),
        pages: pages.clone(),
        cells: cells.clone(),
        runs: runs.clone(),
    };
    assert!(scanner_tables_valid(&(s)));
    s.clone()
}

// pkg/regex/regex.blood:742
pub const WIDE_NONE: usize = usize::MAX;

// pkg/regex/regex.blood:750
#[inline]
pub fn wide_class(mut a: &Scanner, mut d: &[u8], mut at: usize, mut width: usize) -> usize {
    if ((width < 2) || (width > (d.len() - at))) {
        return WIDE_NONE;
    };
    let mut b: usize = ((d)[at] as usize);
    let mut lead: bool = if (width == 2) {
        ((b >= 194) && (b <= 223))
    } else if (width == 3) {
        ((b >= 224) && (b <= 239))
    } else {
        ((b >= 240) && (b <= 244))
    };
    if !(lead) {
        return WIDE_NONE;
    };
    let mut z: usize = (((d)[(at + 1)] as usize) & 63);
    let mut c: usize = if (width == 2) {
        (((b & 31) << 6) | z)
    } else if (width == 3) {
        ((((b & 15) << 12) | (z << 6)) | (((d)[(at + 2)] as usize) & 63))
    } else {
        (((((b & 7) << 18) | (z << 12)) | ((((d)[(at + 2)] as usize) & 63) << 6))
            | (((d)[(at + 3)] as usize) & 63))
    };
    let mut least: usize = if (width == 2) {
        128
    } else if (width == 3) {
        2048
    } else {
        65536
    };
    let mut ok: bool = (((c >= least) && (c <= 1114111)) && ((c < 55296) || (c >= 57344)));
    for i in 1..width {
        if (((d)[(at + i)] & 192) != 128) {
            ok = false;
        };
    }
    if !(ok) {
        WIDE_NONE
    } else if (((*a).pages).len() == 0) {
        (((*a).cells)[0] as usize)
    } else {
        (((*a).cells)[(((((*a).pages)[(c >> 8)] as usize) << 8) | (c & 255))] as usize)
    }
}

// pkg/regex/regex.blood:772
pub fn utf8_can_complete(mut d: &[u8], mut at: usize) -> bool {
    if (at >= d.len()) {
        return false;
    };
    match (|| -> Result<_, Malformed> {
        Ok({
            let _ = (std_bytes_utf8_step(&(d), at))?;
            false
        })
    })() {
        Ok(value) => value,
        Err(Malformed { at: bad }) => (bad == d.len()),
    }
}

// pkg/regex/regex.blood:783
#[inline(always)]
pub fn walk(mut s: &Scanner, mut d: &[u8], mut i: usize, mut open: bool) -> Cut {
    let mut ascii: bool = ((i < d.len()) && ((d)[i] < 128u8));
    let mut initial: usize = if ascii {
        (((*s).first)[((d)[i] as usize)] as usize)
    } else {
        256
    };
    if (initial == 0) {
        return Cut::At { end: i };
    };
    let mut edges: &[Edge] = (&((*s).edges)[0..((*s).edges).len()]);
    {
        let mut p: usize = if ascii { (i + 1) } else { i };
        let mut row: usize = initial;
        let mut saved: usize = i;
        loop {
            if (p >= d.len()) {
                if open {
                    break Cut::Pending;
                };
                break Cut::At {
                    end: if Edge_saves((edges)[(row | (*s).eof)]) {
                        p
                    } else {
                        saved
                    },
                };
            };
            let mut b: u8 = (d)[p];
            let mut width: usize = 1usize;
            let mut key: usize = (b as usize);
            if (b >= 128u8) {
                width = std_text_scalar_len(b);
                if open && (width > (d.len() - p)) && utf8_can_complete(d, p) {
                    break Cut::Pending;
                };
                let mut wide: usize = wide_class(&(*s), d, p, width);
                if (wide == WIDE_NONE) {
                    break Cut::At {
                        end: if (p > i) { p } else { d.len() },
                    };
                };
                key = (wide + 128);
            };
            let mut e: Edge = (edges)[(row | key)];
            let mut next: usize = Edge_next(e);
            let mut last: usize = if Edge_saves(e) { p } else { saved };
            if (next == 0) {
                break Cut::At { end: last };
            };
            if Edge_runs(e) && (width == 1) {
                let mut r: Run = ((*s).runs)[(row >> 8)];
                let mut bulk: usize = {
                    let mut q: usize = (p + 1);
                    loop {
                        if ((d.len() - q) < 8) {
                            break q;
                        };
                        let mut w: usize = std_bytes_load_u64_le(d, q);
                        let mut outside: usize =
                            ((w | (w).wrapping_sub(r.lo)) | (r.hi).wrapping_sub(w));
                        if ((outside & 0x8080808080808080) != 0) {
                            break q;
                        };
                        {
                            (q) = (q + 8);
                            continue;
                        };
                    }
                };
                let mut lo: u8 = ((r.lo & 255) as u8);
                let mut span: u8 = (((r.hi - r.lo) & 255) as u8);
                let mut stop: usize = {
                    let mut q: usize = bulk;
                    loop {
                        if ((q >= d.len()) || (((d)[q]).wrapping_sub(lo) > span)) {
                            break q;
                        };
                        {
                            (q) = (q + 1);
                            continue;
                        };
                    }
                };
                {
                    (p, row, saved) = (stop, row, if Edge_saves(e) { (stop - 1) } else { last });
                    continue;
                };
            } else {
                {
                    (p, row, saved) = ((p + width), next, last);
                    continue;
                };
            };
        }
    }
}

// pkg/regex/regex.blood:823
pub fn end(mut s: &Scanner, mut d: &[u8], mut i: usize) -> usize {
    if (i > d.len()) {
        return d.len();
    };
    match walk(&(*s), d, i, false) {
        Cut::At { end: hi } => hi,
        Cut::Pending => d.len(),
    }
}

// pkg/regex/regex.blood:835
pub fn end_open(mut s: &Scanner, mut d: &[u8], mut i: usize) -> Cut {
    if (i > d.len()) {
        return Cut::At { end: d.len() };
    };
    walk(&(*s), d, i, true)
}
