use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SetSaberFakeGlowColor")]
cordl_type! {
    #[il2cpp("", "SetSaberFakeGlowColor", feature = "SetSaberFakeGlowColor")]
    class SetSaberFakeGlowColor: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _tintColor: crate::UnityEngine::Color,
            pub _saberTypeObject: __il::Gc<crate::GlobalNamespace::SaberTypeObject>,
            pub _parametric3SliceSprite: __il::Gc<crate::GlobalNamespace::Parametric3SliceSpriteController>,
            pub _colorManager: __il::Gc<crate::GlobalNamespace::ColorManager>,
            pub _saberType: crate::GlobalNamespace::SaberType,
        }
        methods {
            ctor fn New();
            inst fn SetColors();
            inst fn Start();
            inst fn _ctor() = ".ctor";
            inst fn set_saberType(value: crate::GlobalNamespace::SaberType);
        }
    }
}
