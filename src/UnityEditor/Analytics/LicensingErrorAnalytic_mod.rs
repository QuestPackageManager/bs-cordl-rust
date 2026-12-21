use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEditor+Analytics+LicensingErrorAnalytic")]
cordl_type! {
    #[il2cpp("UnityEditor.Analytics", "LicensingErrorAnalytic", feature = "UnityEditor+Analytics+LicensingErrorAnalytic")]
    class LicensingErrorAnalytic: crate::UnityEngine::Analytics::AnalyticsEventBase {
        fields {
            pub licensingErrorType: __il::Gc<__il::Il2CppString>,
            pub additionalData: __il::Gc<__il::Il2CppString>,
            pub errorMessage: __il::Gc<__il::Il2CppString>,
            pub correlationId: __il::Gc<__il::Il2CppString>,
            pub sessionId: __il::Gc<__il::Il2CppString>,
        }
        methods {
            static fn CreateLicensingErrorAnalytic() -> __il::Gc<crate::UnityEditor::Analytics::LicensingErrorAnalytic>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
