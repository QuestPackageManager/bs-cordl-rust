use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEditor+Analytics+NavmeshBakingAnalytic")]
cordl_type! {
    #[il2cpp("UnityEditor.Analytics", "NavmeshBakingAnalytic", feature = "UnityEditor+Analytics+NavmeshBakingAnalytic")]
    class NavmeshBakingAnalytic: crate::UnityEngine::Analytics::AnalyticsEventBase, fields_at = 0x2c {
        fields {
            pub new_nav_api: bool,
            pub bake_at_runtime: bool,
            pub height_meshes_count: i32,
            pub offmesh_links_count: i32,
        }
        methods {
            static fn CreateNavmeshBakingAnalytic() -> __il::Gc<crate::UnityEditor::Analytics::NavmeshBakingAnalytic>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
