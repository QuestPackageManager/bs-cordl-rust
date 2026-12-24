use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+VFX+Utility+VFXLightBinder")]
cordl_type! {
    #[il2cpp("UnityEngine.VFX.Utility", "VFXLightBinder", feature = "UnityEngine+VFX+Utility+VFXLightBinder")]
    class VFXLightBinder: crate::UnityEngine::VFX::Utility::VFXBinderBase, marker = UnityObject {
        fields {
            pub m_ColorProperty: __il::Gc<crate::UnityEngine::VFX::Utility::ExposedProperty>,
            pub m_BrightnessProperty: __il::Gc<crate::UnityEngine::VFX::Utility::ExposedProperty>,
            pub m_RadiusProperty: __il::Gc<crate::UnityEngine::VFX::Utility::ExposedProperty>,
            pub Target: __il::Gc<crate::UnityEngine::Light>,
            pub BindColor: bool,
            pub BindBrightness: bool,
            pub BindRadius: bool,
        }
        methods {
            virtual(4) fn IsValid(component: __il::Gc<crate::UnityEngine::VFX::VisualEffect>) -> bool;
            ctor fn New();
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            virtual(9) fn UpdateBinding(component: __il::Gc<crate::UnityEngine::VFX::VisualEffect>);
            inst fn _ctor() = ".ctor";
            inst fn get_BrightnessProperty() -> __il::Gc<__il::Il2CppString>;
            inst fn get_ColorProperty() -> __il::Gc<__il::Il2CppString>;
            inst fn get_RadiusProperty() -> __il::Gc<__il::Il2CppString>;
            inst fn set_BrightnessProperty(value: __il::Gc<__il::Il2CppString>);
            inst fn set_ColorProperty(value: __il::Gc<__il::Il2CppString>);
            inst fn set_RadiusProperty(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
