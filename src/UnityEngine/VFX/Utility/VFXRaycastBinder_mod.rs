use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+VFX+Utility+VFXRaycastBinder")]
cordl_type! {
    #[il2cpp("UnityEngine.VFX.Utility", "VFXRaycastBinder", feature = "UnityEngine+VFX+Utility+VFXRaycastBinder")]
    class VFXRaycastBinder: crate::UnityEngine::VFX::Utility::VFXBinderBase, marker = UnityObject {
        fields {
            pub m_TargetPosition: __il::Gc<crate::UnityEngine::VFX::Utility::ExposedProperty>,
            pub m_TargetNormal: __il::Gc<crate::UnityEngine::VFX::Utility::ExposedProperty>,
            pub m_TargetHit: __il::Gc<crate::UnityEngine::VFX::Utility::ExposedProperty>,
            pub m_TargetPosition_position: __il::Gc<crate::UnityEngine::VFX::Utility::ExposedProperty>,
            pub m_TargetNormal_direction: __il::Gc<crate::UnityEngine::VFX::Utility::ExposedProperty>,
            pub RaycastSource: __il::Gc<crate::UnityEngine::GameObject>,
            pub RaycastDirection: crate::UnityEngine::Vector3,
            pub RaycastDirectionSpace: crate::UnityEngine::VFX::Utility::VFXRaycastBinder_Space,
            pub Layers: crate::UnityEngine::LayerMask,
            pub MaxDistance: f32,
            pub m_HitInfo: crate::UnityEngine::RaycastHit,
        }
        types {
            #[cfg(feature = "UnityEngine+VFX+Utility+VFXRaycastBinder+Space")]
            pub Space = crate::UnityEngine::VFX::Utility::VFXRaycastBinder_Space;
        }
        methods {
            virtual(4) fn IsValid(component: __il::Gc<crate::UnityEngine::VFX::VisualEffect>) -> bool;
            ctor fn New();
            virtual(7) fn OnEnable();
            inst fn OnValidate();
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            virtual(9) fn UpdateBinding(component: __il::Gc<crate::UnityEngine::VFX::VisualEffect>);
            inst fn UpdateSubProperties();
            inst fn _ctor() = ".ctor";
            inst fn get_TargetHit() -> __il::Gc<__il::Il2CppString>;
            inst fn get_TargetNormal() -> __il::Gc<__il::Il2CppString>;
            inst fn get_TargetPosition() -> __il::Gc<__il::Il2CppString>;
            inst fn set_TargetHit(value: __il::Gc<__il::Il2CppString>);
            inst fn set_TargetNormal(value: __il::Gc<__il::Il2CppString>);
            inst fn set_TargetPosition(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+VFX+Utility+VFXRaycastBinder+Space")]
cordl_type! {
    #[il2cpp("UnityEngine.VFX.Utility", "VFXRaycastBinder/Space")]
    enum VFXRaycastBinder_Space: i32 {
        Local = 0i32,
        World = 1i32,
    }
}
