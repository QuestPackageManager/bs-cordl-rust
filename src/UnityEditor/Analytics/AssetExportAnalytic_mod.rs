use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEditor+Analytics+AssetExportAnalytic")]
cordl_type! {
    #[il2cpp("UnityEditor.Analytics", "AssetExportAnalytic", feature = "UnityEditor+Analytics+AssetExportAnalytic")]
    class AssetExportAnalytic: crate::UnityEngine::Analytics::AnalyticsEventBase {
        fields {
            pub package_name: __il::Gc<__il::Il2CppString>,
            pub error_message: __il::Gc<__il::Il2CppString>,
            pub items_count: i32,
            pub asset_extensions: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub include_upm_dependencies: bool,
        }
        methods {
            static fn CreateAssetExportAnalytic() -> __il::Gc<crate::UnityEditor::Analytics::AssetExportAnalytic>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
