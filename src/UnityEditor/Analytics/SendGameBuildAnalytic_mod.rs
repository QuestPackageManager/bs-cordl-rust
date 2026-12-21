use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEditor+Analytics+SendGameBuildAnalytic")]
cordl_type! {
    #[il2cpp("UnityEditor.Analytics", "SendGameBuildAnalytic", feature = "UnityEditor+Analytics+SendGameBuildAnalytic")]
    class SendGameBuildAnalytic: crate::UnityEngine::Analytics::AnalyticsEventBase, fields_at = 0x2c {
        fields {
            pub navmesh_count: i32,
        }
        methods {
            static fn CreateSendGameBuildAnalytic() -> __il::Gc<crate::UnityEditor::Analytics::SendGameBuildAnalytic>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
