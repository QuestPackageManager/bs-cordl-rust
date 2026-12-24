use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ICPUMonitor")]
cordl_type! {
    #[il2cpp("", "ICPUMonitor", feature = "ICPUMonitor")]
    interface ICPUMonitor, contract = ICPUMonitor_Methods {
        implements {
            crate::GlobalNamespace::IPollable,
        }
        methods {
            virtual(0) fn get_utilization() -> f32;
        }
    }
}
