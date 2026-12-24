use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+VFX+Utility+VFXInputButtonBinder")]
cordl_type! {
    #[il2cpp("UnityEngine.VFX.Utility", "VFXInputButtonBinder", feature = "UnityEngine+VFX+Utility+VFXInputButtonBinder")]
    class VFXInputButtonBinder: crate::UnityEngine::VFX::Utility::VFXBinderBase, marker = UnityObject {
        fields {
            pub m_ButtonProperty: __il::Gc<crate::UnityEngine::VFX::Utility::ExposedProperty>,
            pub m_ButtonSmoothProperty: __il::Gc<crate::UnityEngine::VFX::Utility::ExposedProperty>,
            pub ButtonName: __il::Gc<__il::Il2CppString>,
            pub SmoothSpeed: f32,
            pub UseButtonSmooth: bool,
            pub m_CachedSmoothValue: f32,
        }
        methods {
            virtual(4) fn IsValid(component: __il::Gc<crate::UnityEngine::VFX::VisualEffect>) -> bool;
            ctor fn New();
            inst fn Start();
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            virtual(9) fn UpdateBinding(component: __il::Gc<crate::UnityEngine::VFX::VisualEffect>);
            inst fn _ctor() = ".ctor";
            inst fn get_ButtonProperty() -> __il::Gc<__il::Il2CppString>;
            inst fn get_ButtonSmoothProperty() -> __il::Gc<__il::Il2CppString>;
            inst fn set_ButtonProperty(value: __il::Gc<__il::Il2CppString>);
            inst fn set_ButtonSmoothProperty(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
