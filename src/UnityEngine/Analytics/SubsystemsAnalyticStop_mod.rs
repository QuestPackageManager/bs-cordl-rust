use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Analytics+SubsystemsAnalyticStop")]
cordl_type! {
    #[il2cpp("UnityEngine.Analytics", "SubsystemsAnalyticStop", feature = "UnityEngine+Analytics+SubsystemsAnalyticStop")]
    class SubsystemsAnalyticStop: crate::UnityEngine::Analytics::SubsystemsAnalyticBase {
        methods {
            static fn CreateSubsystemsAnalyticStop() -> __il::Gc<crate::UnityEngine::Analytics::SubsystemsAnalyticStop>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
