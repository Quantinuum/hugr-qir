//! Reachable, loop-free LLVM control flow with a shared return exit.

use std::collections::{HashMap, HashSet};

use anyhow::Result;
use itertools::Itertools;

use crate::compilation_error::{CompilationError, SiteLabel};
use crate::guppy_source_locations::SourceLocationId;
use crate::inkwell::{
    basic_block::BasicBlock,
    values::{BasicValue, FunctionValue, InstructionOpcode, Operand},
};
use crate::lower_ssa_vars::direct_successors;

/// A control-flow graph whose reachable blocks contain no cycles.
pub(crate) struct CycleFreeControlFlowGraph<'ctx> {
    pub blocks: Vec<BasicBlock<'ctx>>,
    pub reachable: Vec<bool>,
    successors: Vec<Vec<usize>>,
    order: Vec<usize>,
}

impl<'ctx> CycleFreeControlFlowGraph<'ctx> {
    /// Reject reachable cycles and connect returns to one synthetic exit.
    pub fn new(function: FunctionValue<'ctx>, max_loop_unroll: usize) -> Result<Self> {
        let blocks = function.get_basic_blocks();
        let indices = blocks
            .iter()
            .enumerate()
            .map(|(i, block)| (*block, i))
            .collect::<HashMap<_, _>>();
        let exit = blocks.len();
        let mut successors = vec![Vec::new(); exit + 1];
        for (i, block) in blocks.iter().enumerate() {
            successors[i] = direct_successors(*block)?
                .iter()
                .map(|block| indices[block])
                .collect();
            if block
                .get_terminator()
                .is_some_and(|term| term.get_opcode() == InstructionOpcode::Return)
            {
                successors[i].push(exit);
            }
        }
        let (reachable, order) = if blocks.is_empty() {
            (vec![false], Vec::new())
        } else {
            reachable_topological_order(&successors)
                .map_err(|cycle| cycle_error(&blocks, &successors, &cycle, max_loop_unroll))?
        };
        Ok(Self {
            blocks,
            reachable,
            successors,
            order,
        })
    }

    /// Mark blocks visited on every entry-to-return path, in O(blocks + edges).
    pub fn required_on_return_paths(&self) -> Vec<bool> {
        required_blocks(&self.successors, &self.order, self.blocks.len())
    }

    /// Visit reachable LLVM blocks in topological order, excluding the synthetic exit.
    pub fn topological_blocks(&self) -> impl Iterator<Item = BasicBlock<'ctx>> + '_ {
        self.order
            .iter()
            .filter_map(|&index| self.blocks.get(index).copied())
    }
}

// A branch can leave the DFS path and still rejoin the loop. Walk backwards
// from the header, excluding blocks reachable before entering it so a path
// through an enclosing loop doesn't count as another iteration.
fn loop_members(successors: &[Vec<usize>], header: usize) -> Vec<bool> {
    let mut outside = vec![false; successors.len()];
    let mut pending = vec![0];
    while let Some(block) = pending.pop() {
        if block != header && !outside[block] {
            outside[block] = true;
            pending.extend(&successors[block]);
        }
    }

    let mut predecessors = vec![Vec::new(); successors.len()];
    for (block, targets) in successors.iter().enumerate() {
        if !outside[block] {
            for &target in targets {
                predecessors[target].push(block);
            }
        }
    }
    let mut members = vec![false; successors.len()];
    pending.push(header);
    while let Some(block) = pending.pop() {
        if !members[block] {
            members[block] = true;
            pending.extend(&predecessors[block]);
        }
    }
    members
}

fn cycle_error(
    blocks: &[BasicBlock<'_>],
    successors: &[Vec<usize>],
    cycle: &[usize],
    max_loop_unroll: usize,
) -> CompilationError {
    let members = loop_members(successors, cycle[0]);

    // The first DFS back edge may bypass the exit via a continue or an
    // inlined helper. Include conditions on the other paths through the loop.
    let mut indices = cycle.to_vec();
    let mut loop_blocks: HashSet<_> = cycle.iter().map(|&i| blocks[i]).collect();
    let mut cursor = 0;
    while cursor < indices.len() {
        for &next in &successors[indices[cursor]] {
            if members[next] && loop_blocks.insert(blocks[next]) {
                indices.push(next);
            }
        }
        cursor += 1;
    }
    let conditions = indices.iter().filter_map(|&index| {
        let branch = blocks[index].get_terminator()?;
        let &[left, right] = successors[index].as_slice() else {
            return None;
        };
        if branch.get_opcode() != InstructionOpcode::Br {
            return None;
        }
        let Operand::Value(condition) = branch.get_operand(0)? else {
            return None;
        };
        let location = condition
            .as_instruction_value()
            .filter(|inst| {
                inst.get_parent()
                    .is_some_and(|parent| loop_blocks.contains(&parent))
            })
            .and_then(SourceLocationId::from_instruction)
            .or_else(|| SourceLocationId::from_instruction(branch))?;
        let label = if members[left] != members[right] {
            SiteLabel::LoopExitCondition
        } else {
            SiteLabel::BranchCondition
        };
        Some((location, label))
    });
    let (exits, branches): (Vec<_>, Vec<_>) =
        conditions.partition(|(_, label)| *label == SiteLabel::LoopExitCondition);
    let operations = cycle
        .iter()
        .flat_map(|&index| blocks[index].get_instructions())
        .filter_map(SourceLocationId::from_instruction)
        .map(|id| (id, SiteLabel::RepeatedOperation));
    let sites = exits
        .into_iter()
        .chain(branches)
        .chain(operations)
        .unique_by(|(id, _)| *id);
    CompilationError::cycle(max_loop_unroll, sites)
}

fn reachable_topological_order(
    successors: &[Vec<usize>],
) -> Result<(Vec<bool>, Vec<usize>), Vec<usize>> {
    let mut reachable = vec![false; successors.len()];
    let mut active = vec![false; successors.len()];
    let mut order = Vec::new();
    if successors.is_empty() {
        return Ok((reachable, order));
    }
    reachable[0] = true;
    active[0] = true;
    let mut pending = vec![(0, 0)];
    while let Some((block, next)) = pending.last_mut() {
        let Some(&successor) = successors[*block].get(*next) else {
            active[*block] = false;
            order.push(*block);
            pending.pop();
            continue;
        };
        *next += 1;
        if active[successor] {
            return Err(pending
                .iter()
                .skip_while(|(block, _)| *block != successor)
                .map(|(block, _)| *block)
                .collect());
        }
        if !reachable[successor] {
            reachable[successor] = true;
            active[successor] = true;
            pending.push((successor, 0));
        }
    }
    order.reverse();
    Ok((reachable, order))
}

fn required_blocks(successors: &[Vec<usize>], order: &[usize], exit: usize) -> Vec<bool> {
    let mut can_return = vec![false; successors.len()];
    can_return[exit] = true;
    let mut rank = vec![0; successors.len()];
    for (position, &block) in order.iter().enumerate().rev() {
        rank[block] = position;
        can_return[block] |= successors[block].iter().any(|&next| can_return[next]);
    }
    let mut required = vec![false; successors.len()];
    let mut bypass_until = 0;
    for (position, &block) in order.iter().enumerate() {
        if !can_return[block] {
            continue;
        }
        // A path skips this position exactly when an edge on a returning path
        // starts before it and ends after it. Track the furthest such endpoint;
        // edges starting here only affect subsequent positions.
        required[block] = position >= bypass_until;
        for &next in &successors[block] {
            if can_return[next] {
                bypass_until = bypass_until.max(rank[next]);
            }
        }
    }
    required
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::inkwell::{context::Context, memory_buffer::MemoryBuffer};

    #[test]
    fn loop_uses_branch_location_for_a_parameter_or_hoisted_condition() {
        let ir = cr#"
            define void @run(i1 %flag) !dbg !3 {
            entry:
                %other = xor i1 %flag, true, !dbg !4
                br label %header
            header:
                br i1 %flag, label %body, label %exit, !dbg !5
            body:
                br i1 %other, label %header, label %exit, !dbg !6
            exit:
                ret void
            }
            !llvm.dbg.cu = !{!0}
            !llvm.module.flags = !{!1}
            !0 = distinct !DICompileUnit(language: DW_LANG_Python, file: !2, emissionKind: FullDebug)
            !1 = !{i32 2, !"Debug Info Version", i32 3}
            !2 = !DIFile(filename: "loop.py", directory: "/")
            !3 = distinct !DISubprogram(name: "run", file: !2, unit: !0, spFlags: DISPFlagDefinition)
            !4 = !DILocation(line: 1, column: 1, scope: !3)
            !5 = !DILocation(line: 2, column: 1, scope: !3)
            !6 = !DILocation(line: 3, column: 1, scope: !3)
        "#;
        let context = Context::create();
        let buffer = MemoryBuffer::create_from_memory_range_copy(ir.to_bytes_with_nul(), "loop");
        let module = context.create_module_from_ir(buffer).unwrap();
        let function = module.get_function("run").unwrap();
        let error = CycleFreeControlFlowGraph::new(function, 800).err().unwrap();
        let error = error.downcast_ref::<CompilationError>().unwrap();
        let blocks = function.get_basic_blocks();
        let expected = [1, 2].map(|i| {
            let branch = blocks[i].get_terminator().unwrap();
            (
                SourceLocationId::from_instruction(branch),
                SiteLabel::LoopExitCondition,
            )
        });
        assert_eq!(error.sites, expected);
    }

    #[test]
    fn inner_loop_includes_both_branch_arms_but_excludes_outer_loop() {
        // Both 2 and 3 rejoin at 4. Going through 0 starts a new outer iteration.
        let successors = vec![vec![1], vec![2, 3], vec![4], vec![4], vec![1, 0]];
        assert_eq!(
            loop_members(&successors, 1),
            [false, true, true, true, true]
        );
    }

    fn reaches_exit(successors: &[Vec<usize>], skip: Option<usize>) -> bool {
        let mut visited = vec![false; successors.len()];
        let mut pending = vec![0];
        while let Some(block) = pending.pop() {
            if Some(block) == skip || visited[block] {
                continue;
            }
            if block == successors.len() - 1 {
                return true;
            }
            visited[block] = true;
            pending.extend(successors[block].iter().copied());
        }
        false
    }

    #[test]
    fn required_blocks_match_path_removal_on_small_dags() {
        for size in 2..=6 {
            let edges = (0..size)
                .flat_map(|from| (from + 1..size).map(move |to| (from, to)))
                .collect::<Vec<_>>();
            for mask in 0..1usize << edges.len() {
                let mut successors = vec![Vec::new(); size];
                for (i, &(from, to)) in edges.iter().enumerate() {
                    if mask & (1 << i) != 0 {
                        successors[from].push(to);
                    }
                }
                let (_, order) = reachable_topological_order(&successors).unwrap();
                let actual = required_blocks(&successors, &order, size - 1);
                let has_return = reaches_exit(&successors, None);
                let expected = (0..size)
                    .map(|block| has_return && !reaches_exit(&successors, Some(block)))
                    .collect::<Vec<_>>();
                assert_eq!(actual, expected, "edges: {successors:?}");
            }
        }
    }

    #[test]
    fn handles_deep_control_flow_and_many_return_paths() {
        const BLOCKS: usize = 100_000;
        let mut successors = (1..BLOCKS)
            .map(|next| vec![next, BLOCKS])
            .collect::<Vec<_>>();
        successors.push(vec![BLOCKS]);
        successors.push(Vec::new());
        let (_, order) = reachable_topological_order(&successors).unwrap();
        let required = required_blocks(&successors, &order, BLOCKS);
        assert!(required[0] && required[BLOCKS]);
        assert!(required[1..BLOCKS].iter().all(|&required| !required));
        successors[BLOCKS - 1].push(BLOCKS / 2);
        assert!(reachable_topological_order(&successors).is_err());
    }

    #[test]
    fn nonreturning_paths_do_not_make_outputs_conditional() {
        let successors = vec![vec![2, 1], vec![3], vec![], vec![]];
        let (_, order) = reachable_topological_order(&successors).unwrap();
        assert_eq!(
            required_blocks(&successors, &order, 3),
            vec![true, true, false, true],
        );
    }

    #[test]
    fn unreachable_cycles_are_ignored() {
        let successors = vec![vec![2], vec![1], vec![]];
        let (reachable, order) = reachable_topological_order(&successors).unwrap();
        assert_eq!(reachable, vec![true, false, true]);
        assert_eq!(
            required_blocks(&successors, &order, 2),
            vec![true, false, true]
        );
    }
}
