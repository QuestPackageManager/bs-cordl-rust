use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEditor+Analytics+AssetImportStatusAnalytic")]
cordl_type! {
    #[il2cpp("UnityEditor.Analytics", "AssetImportStatusAnalytic", feature = "UnityEditor+Analytics+AssetImportStatusAnalytic")]
    class AssetImportStatusAnalytic: crate::UnityEngine::Analytics::AnalyticsEventBase {
        fields {
            pub package_name: __il::Gc<__il::Il2CppString>,
            pub package_items_count: i32,
            pub package_import_status: i32,
            pub error_message: __il::Gc<__il::Il2CppString>,
            pub project_assets_count: i32,
            pub unselected_assets_count: i32,
            pub selected_new_assets_count: i32,
            pub selected_changed_assets_count: i32,
            pub unchanged_assets_count: i32,
            pub selected_asset_extensions: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
        }
        methods {
            static fn CreateAssetImportStatusAnalytic() -> __il::Gc<crate::UnityEditor::Analytics::AssetImportStatusAnalytic>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
