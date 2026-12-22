use std::collections::{HashMap, HashSet};
use std::iter::successors;

use hugr::{Hugr, HugrView, Node};
use hugr_core::hugr::hugrmut::HugrMut;
use hugr_core::metadata::LocationRecord;
use tket::TketOp;
use tket_qsystem::extension::qsystem::helios::HeliosOp;

use super::{GuppySourceLocations, SOURCE_LOCATION_COLUMN, SourceLocationId};

impl GuppySourceLocations {
    pub(crate) fn record_call_sites(&mut self, hugr: &mut Hugr, inlined_calls: &HashSet<Node>) {
        // Inlining turns Call nodes into DFGs and retains their location records.
        // Save call sites and recover unannotated allocations before
        // HUGR normalization flattens those DFGs.
        let mut remapped = HashMap::new();
        let mut updates = Vec::new();
        let mut unique_callers = HashMap::<SourceLocationId, Option<SourceLocationId>>::new();
        for node in hugr.nodes() {
            let origin = SourceLocationId::from_node(hugr, node);
            let op = hugr.get_optype(node);
            let inherit_allocation_site = origin.is_none()
                && (op.cast() == Some(HeliosOp::TryQAlloc) || op.cast() == Some(TketOp::QAlloc));
            if origin.is_none() && !inherit_allocation_site {
                continue;
            }
            let parents = successors(hugr.get_parent(node), |&parent| hugr.get_parent(parent));
            if let Some(origin) = origin
                && self
                    .locations
                    .get(origin.0)
                    .is_some_and(|location| !location.is_guppy_standard_library)
            {
                let caller = parents
                    .clone()
                    .filter(|parent| inlined_calls.contains(parent))
                    .last()
                    .and_then(|parent| SourceLocationId::from_node(hugr, parent));
                unique_callers
                    .entry(origin)
                    .and_modify(|previous| {
                        if *previous != caller {
                            *previous = None;
                        }
                    })
                    .or_insert(caller);
            }
            let mut call_sites = parents
                .filter(|&parent| hugr.get_optype(parent).is_dfg())
                .filter_map(|parent| SourceLocationId::from_node(hugr, parent))
                .peekable();
            let Some(origin) = origin.or_else(|| call_sites.peek().copied()) else {
                continue;
            };
            let Some(origin_location) = self.locations.get(origin.0) else {
                continue;
            };
            // A library implementation can span several frames. Attribute it to
            // the expression that called the library, even inside a user helper.
            let call_site = if origin_location.is_guppy_standard_library {
                call_sites.find(|id| {
                    self.locations
                        .get(id.0)
                        .is_some_and(|loc| !loc.is_guppy_standard_library)
                })
            } else {
                call_sites.last()
            };
            let Some(call_site) = call_site else {
                continue;
            };
            let Some(caller_location) = self.locations.get(call_site.0) else {
                continue;
            };
            if origin_location.file == caller_location.file {
                if inherit_allocation_site {
                    updates.push((node, origin.0 + 1));
                }
                continue;
            }
            let location = *remapped.entry((origin, call_site)).or_insert_with(|| {
                let mut location = self.locations[origin.0].clone();
                location.call_site = Some(call_site);
                self.locations.push(location);
                self.locations.len()
            });
            updates.push((node, location));
        }
        // LLVM can merge panic paths from different invocations into one abort.
        // Report a same-file caller only when the origin has one call site.
        for (origin, caller) in unique_callers {
            if let Some(caller) = caller
                && caller != origin
                && self
                    .locations
                    .get(caller.0)
                    .is_some_and(|location| self.locations[origin.0].file == location.file)
            {
                self.locations[origin.0].call_site = Some(caller);
            }
        }
        for (node, line_no) in updates {
            hugr.set_metadata::<LocationRecord>(
                node,
                LocationRecord {
                    kind: "location".to_owned(),
                    line_no,
                    column: SOURCE_LOCATION_COLUMN as usize,
                },
            );
        }
    }
}
