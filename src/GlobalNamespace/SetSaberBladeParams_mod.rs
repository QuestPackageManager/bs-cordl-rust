use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SetSaberBladeParams")]
cordl_type! {
    #[il2cpp("", "SetSaberBladeParams", feature = "SetSaberBladeParams")]
    class SetSaberBladeParams: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _saber: __il::Gc<crate::GlobalNamespace::SaberTypeObject>,
            pub _meshRenderer: __il::Gc<crate::UnityEngine::MeshRenderer>,
            pub _propertyTintColorPairs: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::SetSaberBladeParams_PropertyTintColorPair>>>,
            pub _colorManager: __il::Gc<crate::GlobalNamespace::ColorManager>,
        }
        types {
            #[cfg(feature = "SetSaberBladeParams+PropertyTintColorPair")]
            pub PropertyTintColorPair = crate::GlobalNamespace::SetSaberBladeParams_PropertyTintColorPair;
        }
        methods {
            ctor fn New();
            inst fn Start();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_SetSaberBladeParams+PropertyTintColorPair")]
cordl_type! {
    #[il2cpp("", "SetSaberBladeParams/PropertyTintColorPair", feature = "SetSaberBladeParams+PropertyTintColorPair")]
    class SetSaberBladeParams_PropertyTintColorPair: __il::Il2CppObject {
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
