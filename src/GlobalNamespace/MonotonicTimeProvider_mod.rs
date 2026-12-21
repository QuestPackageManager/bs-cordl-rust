use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MonotonicTimeProvider")]
cordl_type! {
    #[il2cpp("", "MonotonicTimeProvider", feature = "MonotonicTimeProvider")]
    class MonotonicTimeProvider: __il::Il2CppObject {
        implements {
            crate::BGNet::Core::ITimeProvider,
        }
        fields {
            pub _timeSpanTicksPerStopwatchTick: f64,
            pub _startTicks: i64,
            pub _stopwatch: __il::Gc<crate::System::Diagnostics::Stopwatch>,
        }
        methods {
            inst fn GetTicks() -> i64;
            inst fn GetTimeMs() -> i64;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
