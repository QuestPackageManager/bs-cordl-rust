use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+CapsuleCollider")]
cordl_type! {
    #[il2cpp("UnityEngine", "CapsuleCollider", feature = "UnityEngine+CapsuleCollider")]
    class CapsuleCollider: crate::UnityEngine::Collider, marker = UnityObject {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_center() -> crate::UnityEngine::Vector3;
            static fn get_center_Injected(_unity_self: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::Vector3>);
            inst fn get_direction() -> i32;
            static fn get_direction_Injected(_unity_self: crate::System::IntPtr) -> i32;
            inst fn get_height() -> f32;
            static fn get_height_Injected(_unity_self: crate::System::IntPtr) -> f32;
            inst fn get_radius() -> f32;
            static fn get_radius_Injected(_unity_self: crate::System::IntPtr) -> f32;
            inst fn set_center(value: crate::UnityEngine::Vector3);
            static fn set_center_Injected(_unity_self: crate::System::IntPtr, value: __il::ByRef<crate::UnityEngine::Vector3>);
            inst fn set_direction(value: i32);
            static fn set_direction_Injected(_unity_self: crate::System::IntPtr, value: i32);
            inst fn set_height(value: f32);
            static fn set_height_Injected(_unity_self: crate::System::IntPtr, value: f32);
            inst fn set_radius(value: f32);
            static fn set_radius_Injected(_unity_self: crate::System::IntPtr, value: f32);
        }
    }
}
