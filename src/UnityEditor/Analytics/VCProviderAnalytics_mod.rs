use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEditor+Analytics+VCProviderAnalytics")]
cordl_type! {
    #[il2cpp("UnityEditor.Analytics", "VCProviderAnalytics", feature = "UnityEditor+Analytics+VCProviderAnalytics")]
    class VCProviderAnalytics: crate::UnityEngine::Analytics::AnalyticsEventBase {
        fields {
            pub Mode: __il::Gc<__il::Il2CppString>,
        }
        methods {
            static fn CreateVCProviderAnalytics() -> __il::Gc<crate::UnityEditor::Analytics::VCProviderAnalytics>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
