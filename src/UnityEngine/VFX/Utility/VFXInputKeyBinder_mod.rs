use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+VFX+Utility+VFXInputKeyBinder")]
cordl_type! {
    #[il2cpp("UnityEngine.VFX.Utility", "VFXInputKeyBinder", feature = "UnityEngine+VFX+Utility+VFXInputKeyBinder")]
    class VFXInputKeyBinder: crate::UnityEngine::VFX::Utility::VFXBinderBase, marker = UnityObject {
        fields {
            pub m_KeyProperty: __il::Gc<crate::UnityEngine::VFX::Utility::ExposedProperty>,
            pub m_KeySmoothProperty: __il::Gc<crate::UnityEngine::VFX::Utility::ExposedProperty>,
            pub Key: crate::UnityEngine::KeyCode,
            pub SmoothSpeed: f32,
            pub UseKeySmooth: bool,
            pub m_CachedSmoothValue: f32,
        }
        methods {
            virtual(4) fn IsValid(component: __il::Gc<crate::UnityEngine::VFX::VisualEffect>) -> bool;
            ctor fn New();
            inst fn Start();
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            virtual(9) fn UpdateBinding(component: __il::Gc<crate::UnityEngine::VFX::VisualEffect>);
            inst fn _ctor() = ".ctor";
            inst fn get_KeyProperty() -> __il::Gc<__il::Il2CppString>;
            inst fn get_KeySmoothProperty() -> __il::Gc<__il::Il2CppString>;
            inst fn set_KeyProperty(value: __il::Gc<__il::Il2CppString>);
            inst fn set_KeySmoothProperty(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
