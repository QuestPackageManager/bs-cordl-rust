use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Analytics+SubsystemsAnalyticStart")]
cordl_type! {
    #[il2cpp("UnityEngine.Analytics", "SubsystemsAnalyticStart", feature = "UnityEngine+Analytics+SubsystemsAnalyticStart")]
    class SubsystemsAnalyticStart: crate::UnityEngine::Analytics::SubsystemsAnalyticBase {
        methods {
            static fn CreateSubsystemsAnalyticStart() -> __il::Gc<crate::UnityEngine::Analytics::SubsystemsAnalyticStart>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
