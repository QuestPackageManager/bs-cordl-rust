use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEditor+Analytics+StallMarkerAnalytic")]
cordl_type! {
    #[il2cpp("UnityEditor.Analytics", "StallMarkerAnalytic", feature = "UnityEditor+Analytics+StallMarkerAnalytic")]
    class StallMarkerAnalytic: crate::UnityEngine::Analytics::AnalyticsEventBase {
        fields {
            pub Name: __il::Gc<__il::Il2CppString>,
            pub HasProgressMarkup: bool,
            pub Duration: f64,
        }
        methods {
            static fn CreateStallMarkerAnalytic() -> __il::Gc<crate::UnityEditor::Analytics::StallMarkerAnalytic>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
