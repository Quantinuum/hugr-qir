use std::collections::{HashMap, HashSet, VecDeque, hash_map::Entry};
use std::iter::successors;

use hugr::{Hugr, HugrView, Node};
use hugr_core::module_graph::{ModuleGraph, StaticEdge, StaticNode};
use itertools::Itertools;

use super::{GuppySourceLocations, SourceLocationId};
use crate::compilation_error::{CompilationError, SiteLabel, append_wrapped};

pub(super) struct Call {
    caller: String,
    site: SourceLocationId,
}

pub(super) enum Cycle {
    Loop,
    Recursion(Vec<Call>),
}

// A recursive function may also contain an ordinary loop. Only infer recursion
// from a surviving operation if its own HUGR block cannot loop back to it.
fn in_loop(hugr: &Hugr, node: Node) -> bool {
    for parent in successors(hugr.get_parent(node), |&n| hugr.get_parent(n)) {
        let op = hugr.get_optype(parent);
        if op.is_tail_loop() {
            return true;
        }
        if op.is_dataflow_block() {
            let mut seen = HashSet::new();
            let mut pending = vec![parent];
            while let Some(block) = pending.pop() {
                if !seen.insert(block) {
                    continue;
                }
                for next in hugr.output_neighbours(block) {
                    if next == parent {
                        return true;
                    }
                    pending.push(next);
                }
            }
        }
    }
    false
}

pub(super) fn classify_cycle(hugr: &Hugr, error: &CompilationError) -> Option<Cycle> {
    // HUGR keeps recursive calls even when LLVM lowers them to branches.
    if !hugr.nodes().any(|node| {
        let op = hugr.get_optype(node);
        op.is_call() || op.is_call_indirect()
    }) {
        return Some(Cycle::Loop);
    }
    // A recursive helper may have been fully unrolled into a loop body.
    // Match the exit and branch conditions before any repeated operations.
    let mut anchors: HashMap<_, _> = error
        .sites
        .iter()
        .filter_map(|(site, _)| site.map(|id| (id, None)))
        .collect();
    if anchors.is_empty() {
        return None;
    }
    for node in hugr.nodes() {
        if let Some(site) = SourceLocationId::from_node(hugr, node)
            && let Some(anchor) = anchors.get_mut(&site)
            && (anchor.is_none() || hugr.get_optype(node).is_call())
        {
            *anchor = Some(node);
        }
    }
    let mut matches = error
        .sites
        .iter()
        .filter_map(|(site, label)| Some((site.and_then(|id| anchors[&id])?, label)));
    let (anchor, _) = matches.next()?;
    // LLVM can fuse a recursive back edge with an ordinary loop.
    if in_loop(hugr, anchor)
        || matches
            .take_while(|(_, label)| **label != SiteLabel::RepeatedOperation)
            .any(|(node, _)| in_loop(hugr, node))
    {
        return Some(Cycle::Loop);
    }
    let start = successors(hugr.get_parent(anchor), |&n| hugr.get_parent(n))
        .find(|&n| hugr.get_optype(n).is_func_defn())?;
    let first_call = hugr.get_optype(anchor).is_call().then_some(anchor);
    let incoming = find_cycle(hugr, start, first_call)?;
    let mut chain = Vec::new();
    let mut current = start;
    loop {
        let (owner, site) = incoming[&current];
        let name = hugr.get_optype(owner).as_func_defn()?.func_name();
        chain.push(Call {
            caller: name.rsplit('.').next()?.to_owned(),
            site,
        });
        current = owner;
        if current == start {
            chain.reverse();
            return Some(Cycle::Recursion(chain));
        }
    }
}

// Find the shortest path back to the source function, following only direct
// calls with source records. Function references alone do not imply recursion.
fn find_cycle(
    hugr: &Hugr,
    start: Node,
    first_call: Option<Node>,
) -> Option<HashMap<Node, (Node, SourceLocationId)>> {
    let graph = ModuleGraph::new(hugr);
    let mut pending = VecDeque::from([start]);
    let mut incoming = HashMap::new();
    while let Some(caller) = pending.pop_front() {
        for (edge, target) in graph.out_edges(caller) {
            let (&StaticEdge::Call(call), &StaticNode::FuncDefn(callee)) = (edge, target) else {
                continue;
            };
            if caller == start && first_call.is_some_and(|first| first != call) {
                continue;
            }
            let Some(site) = SourceLocationId::from_node(hugr, call) else {
                continue;
            };
            if let Entry::Vacant(entry) = incoming.entry(callee) {
                entry.insert((caller, site));
                if callee == start {
                    return Some(incoming);
                }
                pending.push_back(callee);
            }
        }
    }
    None
}

impl GuppySourceLocations {
    pub(super) fn annotate_recursion(&self, error: &mut CompilationError, mut chain: Vec<Call>) {
        // Start at the first source call so LLVM's choice of back edge doesn't
        // change how a mutually recursive cycle is displayed.
        let first = chain
            .iter()
            .position_min_by_key(|call| {
                let location = &self.locations[call.site.0];
                (&location.file, location.line, location.column)
            })
            .unwrap();
        chain.rotate_left(first);
        let mut names = chain.iter().map(|call| call.caller.as_str()).collect_vec();
        names.push(&chain[0].caller);
        // Show two calls at each end, keeping the endpoints of every shown edge.
        const SIDE: usize = 2;
        if chain.len() > 2 * SIDE + 1 {
            names.splice(SIDE + 1..chain.len() - SIDE, ["…"]);
        }
        error.summary = "The compiler could not unroll recursion.\n".to_owned();
        append_wrapped(
            &mut error.summary,
            "  ",
            "  ",
            &format!("Call cycle: {}", names.join(" → ")),
        );

        let mut sites = Vec::new();
        if chain.len() < 2 * SIDE
            && let Some(&(Some(site), SiteLabel::LoopExitCondition)) = error.sites.first()
            && let Some(site) = self.user_site(site)
            && !chain.iter().any(|call| call.site == site)
        {
            sites.push((Some(site), SiteLabel::RecursionCondition));
        }
        for (i, call) in chain.iter().enumerate() {
            if i >= SIDE && i + SIDE < chain.len() {
                continue;
            }
            let callee = &chain[(i + 1) % chain.len()].caller;
            let label = if chain.len() == 1 {
                "Recursive call.".to_owned()
            } else {
                format!("{} calls {callee}.", call.caller)
            };
            sites.push((Some(call.site), SiteLabel::Text(label)));
        }
        error.sites = sites;
    }
}
