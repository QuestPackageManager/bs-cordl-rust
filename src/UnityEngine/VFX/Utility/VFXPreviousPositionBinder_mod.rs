use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+VFX+Utility+VFXPreviousPositionBinder")]
cordl_type! {
    #[il2cpp("UnityEngine.VFX.Utility", "VFXPreviousPositionBinder", feature = "UnityEngine+VFX+Utility+VFXPreviousPositionBinder")]
    class VFXPreviousPositionBinder: crate::UnityEngine::VFX::Utility::VFXSpaceableBinder, marker = UnityObject {
        fields {
            pub m_Property: __il::Gc<crate::UnityEngine::VFX::Utility::ExposedProperty>,
            pub Target: __il::Gc<crate::UnityEngine::Transform>,
            pub oldPosition: crate::UnityEngine::Vector3,
        }
        methods {
            virtual(4) fn IsValid(component: __il::Gc<crate::UnityEngine::VFX::VisualEffect>) -> bool;
            ctor fn New();
            virtual(7) fn OnEnable();
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            virtual(9) fn UpdateBinding(component: __il::Gc<crate::UnityEngine::VFX::VisualEffect>);
            inst fn _ctor() = ".ctor";
        }
    }
}
