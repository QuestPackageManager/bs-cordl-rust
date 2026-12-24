use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SetSaberGlowColor")]
cordl_type! {
    #[il2cpp("", "SetSaberGlowColor", feature = "SetSaberGlowColor")]
    class SetSaberGlowColor: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _saberTypeObject: __il::Gc<crate::GlobalNamespace::SaberTypeObject>,
            pub _meshRenderer: __il::Gc<crate::UnityEngine::MeshRenderer>,
            pub _propertyTintColorPairs: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::SetSaberGlowColor_PropertyTintColorPair>>>,
            pub _colorManager: __il::Gc<crate::GlobalNamespace::ColorManager>,
            pub _materialPropertyBlock: __il::Gc<crate::UnityEngine::MaterialPropertyBlock>,
            pub _saberType: crate::GlobalNamespace::SaberType,
        }
        types {
            #[cfg(feature = "SetSaberGlowColor+PropertyTintColorPair")]
            pub PropertyTintColorPair = crate::GlobalNamespace::SetSaberGlowColor_PropertyTintColorPair;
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
#[cfg(feature = "cordl_class_SetSaberGlowColor+PropertyTintColorPair")]
cordl_type! {
    #[il2cpp("", "SetSaberGlowColor/PropertyTintColorPair", feature = "SetSaberGlowColor+PropertyTintColorPair")]
    class SetSaberGlowColor_PropertyTintColorPair: __il::Il2CppObject {
        fields {
            pub tintColor: crate::UnityEngine::Color,
            pub property: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
