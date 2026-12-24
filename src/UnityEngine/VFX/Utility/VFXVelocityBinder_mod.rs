use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+VFX+Utility+VFXVelocityBinder")]
cordl_type! {
    #[il2cpp("UnityEngine.VFX.Utility", "VFXVelocityBinder", feature = "UnityEngine+VFX+Utility+VFXVelocityBinder")]
    class VFXVelocityBinder: crate::UnityEngine::VFX::Utility::VFXSpaceableBinder, marker = UnityObject {
        fields {
            pub m_Property: __il::Gc<crate::UnityEngine::VFX::Utility::ExposedProperty>,
            pub Target: __il::Gc<crate::UnityEngine::Transform>,
            pub m_PreviousTime: f32,
            pub m_PreviousPosition: crate::UnityEngine::Vector3,
        }
        methods {
            virtual(4) fn IsValid(component: __il::Gc<crate::UnityEngine::VFX::VisualEffect>) -> bool;
            ctor fn New();
            virtual(5) fn Reset();
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            virtual(9) fn UpdateBinding(component: __il::Gc<crate::UnityEngine::VFX::VisualEffect>);
            inst fn _ctor() = ".ctor";
            inst fn get_Property() -> __il::Gc<__il::Il2CppString>;
            inst fn set_Property(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
