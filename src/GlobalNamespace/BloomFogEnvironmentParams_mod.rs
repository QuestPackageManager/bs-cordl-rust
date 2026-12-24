use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BloomFogEnvironmentParams")]
cordl_type! {
    #[il2cpp("", "BloomFogEnvironmentParams", feature = "BloomFogEnvironmentParams")]
    class BloomFogEnvironmentParams: crate::GlobalNamespace::PersistentScriptableObject, marker = UnityObject {
        fields {
            pub attenuation: f32,
            pub offset: f32,
            pub heightFogStartY: f32,
            pub heightFogHeight: f32,
            pub autoExposureLimit: f32,
            pub legacyAutoExposure: bool,
            pub noteSpawnIntensity: f32,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
