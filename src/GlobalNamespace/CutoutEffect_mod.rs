use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_CutoutEffect")]
cordl_type! {
    #[il2cpp("", "CutoutEffect", feature = "CutoutEffect")]
    class CutoutEffect: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _materialPropertyBlockController: __il::Gc<crate::GlobalNamespace::MaterialPropertyBlockController>,
            pub _useRandomCutoutOffset: __il::Gc<crate::GlobalNamespace::BoolSO>,
            pub _cutoutOffset: crate::UnityEngine::Vector3,
            pub _randomNoiseTexOffset: crate::UnityEngine::Vector3,
            pub _cutout: f32,
        }
        methods {
            ctor fn New();
            inst fn SetCutout_Vector3_1(cutout: f32, cutoutOffset: crate::UnityEngine::Vector3) = "SetCutout";
            inst fn SetCutout_f32_0(cutout: f32) = "SetCutout";
            inst fn Start();
            inst fn _ctor() = ".ctor";
            inst fn get_useRandomCutoutOffset() -> bool;
        }
    }
}
