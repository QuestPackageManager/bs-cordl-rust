use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+VFX+Utility+VFXInputTouchBinder")]
cordl_type! {
    #[il2cpp("UnityEngine.VFX.Utility", "VFXInputTouchBinder", feature = "UnityEngine+VFX+Utility+VFXInputTouchBinder")]
    class VFXInputTouchBinder: crate::UnityEngine::VFX::Utility::VFXBinderBase, marker = UnityObject {
        fields {
            pub m_TouchEnabledProperty: __il::Gc<crate::UnityEngine::VFX::Utility::ExposedProperty>,
            pub m_Parameter: __il::Gc<crate::UnityEngine::VFX::Utility::ExposedProperty>,
            pub m_VelocityParameter: __il::Gc<crate::UnityEngine::VFX::Utility::ExposedProperty>,
            pub TouchIndex: i32,
            pub Target: __il::Gc<crate::UnityEngine::Camera>,
            pub Distance: f32,
            pub SetVelocity: bool,
            pub m_PreviousPosition: crate::UnityEngine::Vector3,
            pub m_PreviousTouch: bool,
        }
        methods {
            inst fn GetTouchCount() -> i32;
            inst fn GetTouchPosition(touchIndex: i32) -> crate::UnityEngine::Vector2;
            virtual(4) fn IsValid(component: __il::Gc<crate::UnityEngine::VFX::VisualEffect>) -> bool;
            ctor fn New();
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            virtual(9) fn UpdateBinding(component: __il::Gc<crate::UnityEngine::VFX::VisualEffect>);
            inst fn _ctor() = ".ctor";
            inst fn get_Parameter() -> __il::Gc<__il::Il2CppString>;
            inst fn get_TouchEnabledProperty() -> __il::Gc<__il::Il2CppString>;
            inst fn get_VelocityParameter() -> __il::Gc<__il::Il2CppString>;
            inst fn set_Parameter(value: __il::Gc<__il::Il2CppString>);
            inst fn set_TouchEnabledProperty(value: __il::Gc<__il::Il2CppString>);
            inst fn set_VelocityParameter(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
