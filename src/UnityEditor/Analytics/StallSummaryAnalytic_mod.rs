use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEditor+Analytics+StallSummaryAnalytic")]
cordl_type! {
    #[il2cpp("UnityEditor.Analytics", "StallSummaryAnalytic", feature = "UnityEditor+Analytics+StallSummaryAnalytic")]
    class StallSummaryAnalytic: crate::UnityEngine::Analytics::AnalyticsEventBase {
        fields {
            pub Duration: f64,
        }
        methods {
            static fn CreateStallSummaryAnalytic() -> __il::Gc<crate::UnityEditor::Analytics::StallSummaryAnalytic>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
