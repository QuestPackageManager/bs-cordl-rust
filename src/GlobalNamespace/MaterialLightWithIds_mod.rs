use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MaterialLightWithIds")]
cordl_type! {
    #[il2cpp("", "MaterialLightWithIds", feature = "MaterialLightWithIds")]
    class MaterialLightWithIds: crate::GlobalNamespace::RuntimeLightWithIds, marker = UnityObject {
        fields {
            pub _meshRenderer: __il::Gc<crate::UnityEngine::MeshRenderer>,
            pub _setAlphaOnly: bool,
            pub _alphaIntoColor: bool,
            pub _setColorOnly: bool,
            pub _colorProperty: __il::Gc<__il::Il2CppString>,
            pub _color: crate::UnityEngine::Color,
            pub _alpha: f32,
            pub _propertyId: i32,
        }
        methods {
            virtual(4) fn Awake();
            virtual(8) fn ColorWasSet(color: crate::UnityEngine::Color);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
