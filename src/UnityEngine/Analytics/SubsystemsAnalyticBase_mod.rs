use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Analytics+SubsystemsAnalyticBase")]
cordl_type! {
    #[il2cpp("UnityEngine.Analytics", "SubsystemsAnalyticBase", feature = "UnityEngine+Analytics+SubsystemsAnalyticBase")]
    class SubsystemsAnalyticBase: crate::UnityEngine::Analytics::AnalyticsEventBase {
        fields {
            pub subsystem: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(eventName: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(eventName: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
