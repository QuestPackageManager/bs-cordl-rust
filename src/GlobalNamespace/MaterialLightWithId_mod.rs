use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MaterialLightWithId")]
cordl_type! {
    #[il2cpp("", "MaterialLightWithId", feature = "MaterialLightWithId")]
    class MaterialLightWithId: crate::GlobalNamespace::LightWithIdMonoBehaviour, marker = UnityObject {
        fields {
            pub _meshRenderer: __il::Gc<crate::UnityEngine::MeshRenderer>,
            pub _setAlphaOnly: bool,
            pub _alphaIntoColor: bool,
            pub _setColorOnly: bool,
            pub _colorProperty: __il::Gc<__il::Il2CppString>,
            pub _alphaIntensity: f32,
            pub _multiplyColorWithAlpha: bool,
            pub _multiplyColor: bool,
            pub _colorMultiplier: f32,
            pub _color: crate::UnityEngine::Color,
            pub _alpha: f32,
            pub _propertyId: i32,
        }
        methods {
            inst fn Awake();
            virtual(11) fn ColorWasSet(color: crate::UnityEngine::Color);
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_color() -> crate::UnityEngine::Color;
        }
    }
}
