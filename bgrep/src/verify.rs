// Runtime for the two finite models defined by the upstream parallel tests.
#[derive(Debug, Clone, PartialEq)]
pub enum verify_FailureKind {
    Deadlock,
    Custom { value: String },
}
#[derive(Debug)]
pub struct verify_FailureId(String, verify_FailureKind);
fn verify_FailureId_invariant(s: String, k: verify_FailureKind) -> verify_FailureId {
    verify_FailureId(s, k)
}
pub enum verify_Property<P> {
    EventuallyAlways { pred: P },
    LeadsTo { trigger: P, response: P },
}
pub enum verify_Fairness<L> {
    Weak { law: L },
}
#[derive(Debug)]
pub struct verify_Refused;
#[derive(Clone)]
pub struct verify_ExploreOptions {
    name: String,
    deadlock: bool,
}
enum verify_ProofStats {
    Graph {
        states: usize,
        edges: usize,
        depth: u32,
        folded: usize,
    },
}
enum verify_Proof {
    Proved { stats: verify_ProofStats },
    Failed(Vec<verify_FailureId>),
}
struct Campaign {
    name: String,
    seed: usize,
    trials: usize,
    max_steps: usize,
    shrink_replays: usize,
}
#[derive(Clone)]
struct verify_BreakVerdict(String, bool);
fn verify_breaks(
    name: String,
    p: verify_Proof,
    scope: Option<String>,
    why: Option<verify_FailureKind>,
) -> verify_BreakVerdict {
    let ok = matches!(p,verify_Proof::Failed(ref v) if v.iter().any(|x|scope.as_ref()==Some(&x.0)&&why.as_ref()==Some(&x.1)));
    verify_BreakVerdict(name, ok)
}
fn verify_all_break(v: impl AsRef<[verify_BreakVerdict]>) -> Result<usize, String> {
    for x in v.as_ref() {
        if !x.1 {
            return Err(x.0.clone());
        }
    }
    Ok(v.as_ref().len())
}
trait Model: Copy {
    type S: Copy + Eq + std::hash::Hash;
    type A: Copy;
    fn init(self, v: &mut Vec<Self::S>);
    fn acts(self, s: Self::S, v: &mut Vec<Self::A>);
    fn step(self, s: Self::S, a: Self::A) -> Option<Self::S>;
    fn check(self, s: Self::S, v: &mut Vec<verify_FailureId>);
    fn canonical(self, s: Self::S) -> Self::S {
        s
    }
}
macro_rules! model {
    ($m:ty,$s:ty,$a:ty,$init:ident,$acts:ident,$step:ident,$check:ident,$canon:expr) => {
        impl Model for $m {
            type S = $s;
            type A = $a;
            fn init(self, v: &mut Vec<$s>) {
                $init(self, v)
            }
            fn acts(self, s: $s, v: &mut Vec<$a>) {
                $acts(self, s, v)
            }
            fn step(self, s: $s, a: $a) -> Option<$s> {
                $step(self, s, a)
            }
            fn check(self, s: $s, v: &mut Vec<verify_FailureId>) {
                $check(self, s, v)
            }
            fn canonical(self, s: $s) -> $s {
                ($canon)(self, s)
            }
        }
    };
}
model!(
    BgrepParSpec,
    ParState,
    ParAct,
    BgrepParSpec_init,
    BgrepParSpec_actions,
    BgrepParSpec_step,
    BgrepParSpec_check,
    BgrepParSpec_canonical
);
model!(
    ReorderSinkSpec,
    ReorderSpecState,
    ReorderAct,
    ReorderSinkSpec_init,
    ReorderSinkSpec_actions,
    ReorderSinkSpec_step,
    ReorderSinkSpec_check,
    |_, s| s
);
struct Spec<M>(M, bool);
struct Graph<M: Model> {
    states: Vec<M::S>,
    edges: Vec<Vec<(M::A, usize)>>,
}
struct Search<M: Model> {
    verdict: verify_Proof,
    space: Graph<M>,
}
fn verify_spec<M: Model>(m: M) -> Spec<M> {
    Spec(m, false)
}
impl<M: Model> Spec<M> {
    fn fold(&self) -> Self {
        Self(self.0, true)
    }
    fn try_explore(&self, o: verify_ExploreOptions) -> Search<M> {
        let m = self.0;
        let mut states = vec![];
        m.init(&mut states);
        let mut ids: HashMap<_, _> = states
            .iter()
            .copied()
            .enumerate()
            .map(|(i, s)| (s, i))
            .collect();
        let mut depth = vec![0u32; states.len()];
        let mut edges = vec![];
        let mut broken = vec![];
        let mut folded = 0;
        let mut count = 0;
        while edges.len() < states.len() {
            let i = edges.len();
            let s = states[i];
            m.check(s, &mut broken);
            if !broken.is_empty() {
                break;
            }
            let mut acts = vec![];
            m.acts(s, &mut acts);
            let mut row = vec![];
            for a in acts {
                if let Some(mut t) = m.step(s, a) {
                    if self.1 {
                        let u = m.canonical(t);
                        folded += usize::from(u != t);
                        t = u
                    }
                    let j = *ids.entry(t).or_insert_with(|| {
                        states.push(t);
                        depth.push(depth[i] + 1);
                        states.len() - 1
                    });
                    row.push((a, j));
                    count += 1;
                }
            }
            if o.deadlock && row.is_empty() {
                broken.push(verify_FailureId(
                    "state".into(),
                    verify_FailureKind::Deadlock,
                ));
                break;
            }
            edges.push(row);
        }
        let verdict = if broken.is_empty() {
            verify_Proof::Proved {
                stats: verify_ProofStats::Graph {
                    states: states.len(),
                    edges: count,
                    depth: *depth.last().unwrap(),
                    folded,
                },
            }
        } else {
            verify_Proof::Failed(broken)
        };
        Search {
            verdict,
            space: Graph { states, edges },
        }
    }
    fn campaign(&self, c: Campaign) {
        let m = self.0;
        let mut init = vec![];
        m.init(&mut init);
        for n in 0..c.trials {
            let mut rng = std_rand_seeded(c.seed + n);
            let mut s = init[rng.below(init.len())];
            for _ in 0..c.max_steps {
                let mut acts = vec![];
                m.acts(s, &mut acts);
                let next: Vec<_> = acts.into_iter().filter_map(|a| m.step(s, a)).collect();
                assert!(!next.is_empty());
                s = next[rng.below(next.len())];
                let mut broken = vec![];
                m.check(s, &mut broken);
                assert!(broken.is_empty(), "{} {n}: {broken:?}", c.name)
            }
        }
    }
}
impl Spec<ReorderSinkSpec> {
    fn refine(
        &self,
        g: Graph<ReorderSinkSpec>,
        mut sut: ReorderSinkSut,
        name: &str,
        project: impl Fn(ReorderSpecState) -> ReorderSpecState,
    ) {
        ReorderSinkSut_reset(&mut sut);
        let mut snaps = vec![ReorderSinkSut_save(&sut)];
        for (i, row) in g.edges.iter().enumerate() {
            for &(a, j) in row {
                ReorderSinkSut_restore(&mut sut, snaps[i].clone());
                assert_eq!(ReorderSinkSut_observe(&sut), project(g.states[i]));
                ReorderSinkSut_apply(&mut sut, a).unwrap();
                assert_eq!(
                    ReorderSinkSut_observe(&sut),
                    project(g.states[j]),
                    "{name} {i} {a:?}"
                );
                if j == snaps.len() {
                    snaps.push(ReorderSinkSut_save(&sut))
                }
            }
        }
    }
}
impl Spec<BgrepParSpec> {
    fn liveness(&self, g: Graph<BgrepParSpec>, name: &str) {
        let m = self.0;
        let mut props = vec![];
        let mut fair = vec![];
        BgrepParSpec_properties(m, &mut props, &mut fair);
        let n = g.states.len();
        assert_eq!(n, g.edges.len());
        // Check strongly connected components of the graph with responses removed.
        for property in props {
            let mut seen = vec![false; n];
            let mut order = vec![];
            let mut rev = vec![vec![]; n];
            let eligible = |i: usize| match property {
                verify_Property::EventuallyAlways { .. } => true,
                verify_Property::LeadsTo { response, .. } => {
                    !BgrepParSpec_holds(m, response, g.states[i])
                }
            };
            fn visit(
                g: &Graph<BgrepParSpec>,
                i: usize,
                seen: &mut [bool],
                order: &mut Vec<usize>,
                allow: &impl Fn(usize) -> bool,
            ) {
                if seen[i] || !allow(i) {
                    return;
                }
                seen[i] = true;
                for &(_, j) in &g.edges[i] {
                    visit(g, j, seen, order, allow)
                }
                order.push(i)
            }
            for i in 0..n {
                for &(_, j) in &g.edges[i] {
                    rev[j].push(i)
                }
                if let verify_Property::LeadsTo { trigger, .. } = property
                    && !BgrepParSpec_holds(m, trigger, g.states[i])
                {
                    continue;
                }
                visit(&g, i, &mut seen, &mut order, &eligible)
            }
            while let Some(i) = order.pop() {
                if !seen[i] {
                    continue;
                }
                let mut stack = vec![i];
                let mut cc = HashSet::new();
                while let Some(k) = stack.pop() {
                    if seen[k] {
                        seen[k] = false;
                        cc.insert(k);
                        stack.extend(rev[k].iter().copied())
                    }
                }
                if cc.len() == 1 && !g.edges[i].iter().any(|&(_, j)| j == i) {
                    continue;
                }
                let weak_fair = fair.iter().all(|&verify_Fairness::Weak { law }| {
                    cc.iter().any(|&k| {
                        let mut enabled = false;
                        for &(a, j) in &g.edges[k] {
                            if BgrepParSpec_law(m, a) == Some(law) {
                                enabled = true;
                                if cc.contains(&j) {
                                    return true;
                                }
                            }
                        }
                        !enabled
                    })
                });
                if weak_fair {
                    match property {
                        verify_Property::EventuallyAlways { pred } => assert!(
                            cc.iter().all(|&j| BgrepParSpec_holds(m, pred, g.states[j])),
                            "{name}"
                        ),
                        _ => panic!("{name}: missing response"),
                    }
                }
            }
        }
    }
}
fn verify_Spec_render_statechart(_: BgrepParSpec, name: String, r: Search<BgrepParSpec>) -> String {
    let phase = |p: WorkerPhase| {
        format!("{p:?}")
            .split_whitespace()
            .next()
            .unwrap()
            .to_owned()
    };
    let g = r.space;
    let mut lines = std::collections::BTreeSet::new();
    lines.insert(format!("[*] --> {}", phase(g.states[0].w0)));
    for (i, row) in g.edges.iter().enumerate() {
        let s = g.states[i];
        if is_terminated_cleanly(s) {
            lines.insert(format!("{} --> [*]", phase(s.w0)));
        }
        for &(_, j) in row {
            let t = g.states[j];
            for (a, b) in [(s.w0, t.w0), (s.w1, t.w1)] {
                if a != b {
                    lines.insert(format!("{} --> {}", phase(a), phase(b)));
                }
            }
        }
    }
    format!(
        "%% verdict: {} {name}\nstateDiagram-v2\n{}\n",
        if matches!(r.verdict, verify_Proof::Proved { .. }) {
            "PROVED"
        } else {
            "FAILED"
        },
        lines.into_iter().collect::<Vec<_>>().join("\n")
    )
}
