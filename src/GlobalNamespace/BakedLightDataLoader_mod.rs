use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BakedLightDataLoader")]
cordl_type! {
    #[il2cpp("", "BakedLightDataLoader", feature = "BakedLightDataLoader")]
    class BakedLightDataLoader: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _lightmapData: __il::Gc<crate::GlobalNamespace::LightmapDataSO>,
            pub _blackTexture: __il::Gc<crate::UnityEngine::Texture2D>,
        }
        methods {
            ctor fn New();
            inst fn SetTextureDataToShaders();
            inst fn Start();
            inst fn _ctor() = ".ctor";
            inst fn get_lightmapData() -> __il::Gc<crate::GlobalNamespace::LightmapDataSO>;
            inst fn set_lightmapData(value: __il::Gc<crate::GlobalNamespace::LightmapDataSO>);
        }
    }
}
