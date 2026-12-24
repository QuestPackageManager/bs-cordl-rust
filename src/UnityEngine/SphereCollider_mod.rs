use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+SphereCollider")]
cordl_type! {
    #[il2cpp("UnityEngine", "SphereCollider", feature = "UnityEngine+SphereCollider")]
    class SphereCollider: crate::UnityEngine::Collider, marker = UnityObject {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_center() -> crate::UnityEngine::Vector3;
            static fn get_center_Injected(_unity_self: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::Vector3>);
            inst fn get_radius() -> f32;
            static fn get_radius_Injected(_unity_self: crate::System::IntPtr) -> f32;
            inst fn set_center(value: crate::UnityEngine::Vector3);
            static fn set_center_Injected(_unity_self: crate::System::IntPtr, value: __il::ByRef<crate::UnityEngine::Vector3>);
            inst fn set_radius(value: f32);
            static fn set_radius_Injected(_unity_self: crate::System::IntPtr, value: f32);
        }
    }
}
