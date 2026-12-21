use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEditor+Analytics+AssetImportAnalytic")]
cordl_type! {
    #[il2cpp("UnityEditor.Analytics", "AssetImportAnalytic", feature = "UnityEditor+Analytics+AssetImportAnalytic")]
    class AssetImportAnalytic: crate::UnityEngine::Analytics::AnalyticsEventBase {
        fields {
            pub package_name: __il::Gc<__il::Il2CppString>,
            pub package_import_choice: i32,
        }
        methods {
            static fn CreateAssetImportAnalytic() -> __il::Gc<crate::UnityEditor::Analytics::AssetImportAnalytic>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
