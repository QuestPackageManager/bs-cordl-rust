use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEditor+Analytics+LicensingInitAnalytic")]
cordl_type! {
    #[il2cpp("UnityEditor.Analytics", "LicensingInitAnalytic", feature = "UnityEditor+Analytics+LicensingInitAnalytic")]
    class LicensingInitAnalytic: crate::UnityEngine::Analytics::AnalyticsEventBase {
        fields {
            pub licensingProtocolVersion: __il::Gc<__il::Il2CppString>,
            pub licensingClientVersion: __il::Gc<__il::Il2CppString>,
            pub channelType: __il::Gc<__il::Il2CppString>,
            pub initTime: f64,
            pub isLegacy: bool,
            pub sessionId: __il::Gc<__il::Il2CppString>,
            pub correlationId: __il::Gc<__il::Il2CppString>,
        }
        methods {
            static fn CreateLicensingInitAnalytic() -> __il::Gc<crate::UnityEditor::Analytics::LicensingInitAnalytic>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
