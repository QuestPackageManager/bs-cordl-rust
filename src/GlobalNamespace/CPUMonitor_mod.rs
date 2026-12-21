use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_CPUMonitor")]
cordl_type! {
    #[il2cpp("", "CPUMonitor", feature = "CPUMonitor")]
    class CPUMonitor: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::ICPUMonitor,
            crate::GlobalNamespace::IPollable,
        }
        fields {
            pub _utilization: __il::Gc<crate::GlobalNamespace::RollingAverage>,
            pub _currentProcess: __il::Gc<crate::System::Diagnostics::Process>,
            pub _processorCount: i32,
            pub _lastSampleTime: i64,
            pub _lastSampleValue: i64,
        }
        methods {
            ctor fn New();
            inst fn PollUpdate();
            inst fn _ctor() = ".ctor";
            inst fn get_utilization() -> f32;
        }
    }
}
