use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LightmapDataSO")]
cordl_type! {
    #[il2cpp("", "LightmapDataSO", feature = "LightmapDataSO")]
    class LightmapDataSO: crate::GlobalNamespace::PersistentScriptableObject, marker = UnityObject {
        fields {
            pub _lightmap1: __il::Gc<crate::UnityEngine::Texture2D>,
            pub _lightmap2: __il::Gc<crate::UnityEngine::Texture2D>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_lightmap1() -> __il::Gc<crate::UnityEngine::Texture2D>;
            inst fn get_lightmap2() -> __il::Gc<crate::UnityEngine::Texture2D>;
            inst fn set_lightmap1(value: __il::Gc<crate::UnityEngine::Texture2D>);
            inst fn set_lightmap2(value: __il::Gc<crate::UnityEngine::Texture2D>);
        }
    }
}
