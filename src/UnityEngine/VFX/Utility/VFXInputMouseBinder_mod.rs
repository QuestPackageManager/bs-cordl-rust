use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+VFX+Utility+VFXInputMouseBinder")]
cordl_type! {
    #[il2cpp("UnityEngine.VFX.Utility", "VFXInputMouseBinder", feature = "UnityEngine+VFX+Utility+VFXInputMouseBinder")]
    class VFXInputMouseBinder: crate::UnityEngine::VFX::Utility::VFXBinderBase, marker = UnityObject {
        fields {
            pub m_MouseLeftClickProperty: __il::Gc<crate::UnityEngine::VFX::Utility::ExposedProperty>,
            pub m_MouseRightClickProperty: __il::Gc<crate::UnityEngine::VFX::Utility::ExposedProperty>,
            pub m_PositionProperty: __il::Gc<crate::UnityEngine::VFX::Utility::ExposedProperty>,
            pub m_VelocityProperty: __il::Gc<crate::UnityEngine::VFX::Utility::ExposedProperty>,
            pub Target: __il::Gc<crate::UnityEngine::Camera>,
            pub Distance: f32,
            pub SetVelocity: bool,
            pub CheckLeftClick: bool,
            pub CheckRightClick: bool,
            pub m_PreviousPosition: crate::UnityEngine::Vector3,
        }
        methods {
            inst fn GetMousePosition() -> crate::UnityEngine::Vector2;
            inst fn IsLeftClickPressed() -> bool;
            inst fn IsRightClickPressed() -> bool;
            virtual(4) fn IsValid(component: __il::Gc<crate::UnityEngine::VFX::VisualEffect>) -> bool;
            ctor fn New();
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            virtual(9) fn UpdateBinding(component: __il::Gc<crate::UnityEngine::VFX::VisualEffect>);
            inst fn _ctor() = ".ctor";
            inst fn get_MouseLeftClickProperty() -> __il::Gc<__il::Il2CppString>;
            inst fn get_MouseRightClickProperty() -> __il::Gc<__il::Il2CppString>;
            inst fn get_PositionProperty() -> __il::Gc<__il::Il2CppString>;
            inst fn get_VelocityProperty() -> __il::Gc<__il::Il2CppString>;
            inst fn set_MouseLeftClickProperty(value: __il::Gc<__il::Il2CppString>);
            inst fn set_MouseRightClickProperty(value: __il::Gc<__il::Il2CppString>);
            inst fn set_PositionProperty(value: __il::Gc<__il::Il2CppString>);
            inst fn set_VelocityProperty(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
