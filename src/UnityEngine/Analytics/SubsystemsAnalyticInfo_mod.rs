use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Analytics+SubsystemsAnalyticInfo")]
cordl_type! {
    #[il2cpp("UnityEngine.Analytics", "SubsystemsAnalyticInfo", feature = "UnityEngine+Analytics+SubsystemsAnalyticInfo")]
    class SubsystemsAnalyticInfo: crate::UnityEngine::Analytics::SubsystemsAnalyticBase {
        fields {
            pub id: __il::Gc<__il::Il2CppString>,
            pub plugin_name: __il::Gc<__il::Il2CppString>,
            pub version: __il::Gc<__il::Il2CppString>,
            pub library_name: __il::Gc<__il::Il2CppString>,
        }
        methods {
            static fn CreateSubsystemsAnalyticInfo() -> __il::Gc<crate::UnityEngine::Analytics::SubsystemsAnalyticInfo>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
