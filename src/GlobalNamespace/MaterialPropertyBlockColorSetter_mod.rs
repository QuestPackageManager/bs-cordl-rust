use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MaterialPropertyBlockColorSetter")]
cordl_type! {
    #[il2cpp("", "MaterialPropertyBlockColorSetter", feature = "MaterialPropertyBlockColorSetter")]
    class MaterialPropertyBlockColorSetter: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _useTestColor: bool,
            pub _testColor: crate::UnityEngine::Color,
            pub _property: __il::Gc<__il::Il2CppString>,
            pub _materialPropertyBlockController: __il::Gc<crate::GlobalNamespace::MaterialPropertyBlockController>,
            pub _inverseAlpha: bool,
            pub _disableOnZeroAlpha: bool,
            pub _sendAlphaToProperty: bool,
            pub _alphaProperty: __il::Gc<__il::Il2CppString>,
            pub _multiplyWithAlpha: bool,
            pub _propertyId: i32,
            pub _alphaPropertyId: i32,
            pub _isInitialized: bool,
        }
        methods {
            inst fn AddNecessaryComponents();
            inst fn Awake();
            inst fn InitIfNeeded();
            ctor fn New();
            inst fn OnValidate();
            inst fn SetColor(color: crate::UnityEngine::Color);
            inst fn _ctor() = ".ctor";
            inst fn get_color() -> crate::UnityEngine::Color;
            inst fn get_materialPropertyBlockController() -> __il::Gc<crate::GlobalNamespace::MaterialPropertyBlockController>;
            inst fn set_materialPropertyBlockController(value: __il::Gc<crate::GlobalNamespace::MaterialPropertyBlockController>);
        }
    }
}
