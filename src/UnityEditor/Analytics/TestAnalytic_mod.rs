use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEditor+Analytics+TestAnalytic")]
cordl_type! {
    #[il2cpp("UnityEditor.Analytics", "TestAnalytic", feature = "UnityEditor+Analytics+TestAnalytic")]
    class TestAnalytic: crate::UnityEngine::Analytics::AnalyticsEventBase, fields_at = 0x2c {
        fields {
            pub param: i32,
        }
        methods {
            static fn CreateTestAnalytic() -> __il::Gc<crate::UnityEditor::Analytics::TestAnalytic>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
