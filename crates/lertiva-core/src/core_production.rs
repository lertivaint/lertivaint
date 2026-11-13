//! C1 ölçek D — çekirdek / IPC / policy üretim kapısı (secret gerektirmez).

use crate::ipc_codec;
use crate::perf_budget;

/// Üretim çekirdek kapısı (rakip derinliği C1 D100).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoreProductionGate {
    pub ready: bool,
    pub ipc_bounded_decode: bool,
    pub perf_budget_sealed: bool,
}

pub fn evaluate_core_production_gate() -> CoreProductionGate {
    let ipc_bounded_decode = ipc_codec::ipc_production_path_self_test();
    let perf_budget_sealed = perf_budget::c1_perf_budget_competitor_gate();
    let ready = ipc_bounded_decode && perf_budget_sealed;
    CoreProductionGate {
        ready,
        ipc_bounded_decode,
        perf_budget_sealed,
    }
}

/// Rakip derinliği — çekirdek %100 kod kapısı (ölçek D tanımı).
pub fn c1_core_depth_competitor_gate() -> bool {
    evaluate_core_production_gate().ready && lertiva_policy::c1_policy_depth_competitor_gate()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn c1_core_depth_competitor_gate_sealed() {
        let gate = evaluate_core_production_gate();
        assert!(gate.ipc_bounded_decode);
        assert!(gate.perf_budget_sealed);
        assert!(c1_core_depth_competitor_gate());
    }
}
