use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+VFX+Utility+VFXPositionBinder")]
cordl_type! {
    #[il2cpp("UnityEngine.VFX.Utility", "VFXPositionBinder", feature = "UnityEngine+VFX+Utility+VFXPositionBinder")]
    class VFXPositionBinder: crate::UnityEngine::VFX::Utility::VFXSpaceableBinder, marker = UnityObject {
        fields {
            pub m_Property: __il::Gc<crate::UnityEngine::VFX::Utility::ExposedProperty>,
            pub Target: __il::Gc<crate::UnityEngine::Transform>,
        }
        methods {
            virtual(4) fn IsValid(component: __il::Gc<crate::UnityEngine::VFX::VisualEffect>) -> bool;
            ctor fn New();
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            virtual(9) fn UpdateBinding(component: __il::Gc<crate::UnityEngine::VFX::VisualEffect>);
            inst fn _ctor() = ".ctor";
            inst fn get_Property() -> __il::Gc<__il::Il2CppString>;
            inst fn set_Property(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
