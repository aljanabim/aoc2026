use super::op::Op;
use std::collections::HashSet;

pub(super) fn explore(initial: i64, ops: &Vec<Op>, set: &mut HashSet<i64>) {
    for op in ops {
        let new_val = op.apply(initial);
        if new_val < 10000 && set.insert(new_val) {
            explore(new_val, ops, set);
        }
    }
}
