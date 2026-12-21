use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEditor+Analytics+BuildAssetBundleAnalytic")]
cordl_type! {
    #[il2cpp("UnityEditor.Analytics", "BuildAssetBundleAnalytic", feature = "UnityEditor+Analytics+BuildAssetBundleAnalytic")]
    class BuildAssetBundleAnalytic: crate::UnityEngine::Analytics::AnalyticsEventBase, fields_at = 0x2c {
        fields {
            pub success: bool,
            pub error: __il::Gc<__il::Il2CppString>,
        }
        methods {
            static fn CreateBuildAssetBundleAnalytic() -> __il::Gc<crate::UnityEditor::Analytics::BuildAssetBundleAnalytic>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
