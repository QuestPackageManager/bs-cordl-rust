use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEditor+Analytics+CollabOperationAnalytic")]
cordl_type! {
    #[il2cpp("UnityEditor.Analytics", "CollabOperationAnalytic", feature = "UnityEditor+Analytics+CollabOperationAnalytic")]
    class CollabOperationAnalytic: crate::UnityEngine::Analytics::AnalyticsEventBase {
        fields {
            pub category: __il::Gc<__il::Il2CppString>,
            pub operation: __il::Gc<__il::Il2CppString>,
            pub result: __il::Gc<__il::Il2CppString>,
            pub start_ts: i64,
            pub duration: i64,
        }
        methods {
            static fn CreateCollabOperationAnalytic() -> __il::Gc<crate::UnityEditor::Analytics::CollabOperationAnalytic>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
