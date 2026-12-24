use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+VFX+Utility+VFXSphereBinder")]
cordl_type! {
    #[il2cpp("UnityEngine.VFX.Utility", "VFXSphereBinder", feature = "UnityEngine+VFX+Utility+VFXSphereBinder")]
    class VFXSphereBinder: crate::UnityEngine::VFX::Utility::VFXSpaceableBinder, marker = UnityObject {
        fields {
            pub m_Property: __il::Gc<crate::UnityEngine::VFX::Utility::ExposedProperty>,
            pub Target: __il::Gc<crate::UnityEngine::SphereCollider>,
            pub m_Old_Center: __il::Gc<crate::UnityEngine::VFX::Utility::ExposedProperty>,
            pub m_New_Center: __il::Gc<crate::UnityEngine::VFX::Utility::ExposedProperty>,
            pub m_Radius: __il::Gc<crate::UnityEngine::VFX::Utility::ExposedProperty>,
        }
        methods {
            inst fn GetSphereColliderScale(scale: crate::UnityEngine::Vector3) -> f32;
            virtual(4) fn IsValid(component: __il::Gc<crate::UnityEngine::VFX::VisualEffect>) -> bool;
            ctor fn New();
            virtual(7) fn OnEnable();
            inst fn OnValidate();
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            virtual(9) fn UpdateBinding(component: __il::Gc<crate::UnityEngine::VFX::VisualEffect>);
            inst fn UpdateSubProperties();
            inst fn _ctor() = ".ctor";
            inst fn get_Property() -> __il::Gc<__il::Il2CppString>;
            inst fn set_Property(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
