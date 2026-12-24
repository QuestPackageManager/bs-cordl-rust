use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MirrorRendererSO")]
cordl_type! {
    #[il2cpp("", "MirrorRendererSO", feature = "MirrorRendererSO")]
    class MirrorRendererSO: crate::GlobalNamespace::PersistentScriptableObject, marker = UnityObject {
        fields {
            pub _reflectLayers: crate::UnityEngine::LayerMask,
            pub _stereoTextureWidth: i32,
            pub _stereoTextureHeight: i32,
            pub _monoTextureWidth: i32,
            pub _monoTextureHeight: i32,
            pub _maxAntiAliasing: i32,
            pub _mirrorType: crate::GlobalNamespace::MirrorType,
            pub _antialiasing: i32,
        }
        consts {
            kWaterLayer: i32 = 4i32;
        }
        methods {
            inst fn Awake();
            inst fn Init(mirrorType: crate::GlobalNamespace::MirrorType, reflectLayers: crate::UnityEngine::LayerMask, stereoTextureWidth: i32, stereoTextureHeight: i32, monoTextureWidth: i32, monoTextureHeight: i32, maxAntiAliasing: i32);
            ctor fn New();
            inst fn OnValidate();
            inst fn ValidateParams();
            inst fn _ctor() = ".ctor";
            inst fn get_antiAliasing() -> i32;
            inst fn get_mirrorType() -> crate::GlobalNamespace::MirrorType;
            inst fn get_monoTextureHeight() -> i32;
            inst fn get_monoTextureWidth() -> i32;
            inst fn get_reflectLayers() -> crate::UnityEngine::LayerMask;
            inst fn get_stereoTextureHeight() -> i32;
            inst fn get_stereoTextureWidth() -> i32;
        }
    }
}
