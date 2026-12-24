use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+CharacterController")]
cordl_type! {
    #[il2cpp("UnityEngine", "CharacterController", feature = "UnityEngine+CharacterController")]
    class CharacterController: crate::UnityEngine::Collider, marker = UnityObject {
        methods {
            inst fn Move(motion: crate::UnityEngine::Vector3) -> crate::UnityEngine::CollisionFlags;
            static fn Move_Injected(_unity_self: crate::System::IntPtr, motion: __il::ByRef<crate::UnityEngine::Vector3>) -> crate::UnityEngine::CollisionFlags;
            ctor fn New();
            inst fn SimpleMove(speed: crate::UnityEngine::Vector3) -> bool;
            static fn SimpleMove_Injected(_unity_self: crate::System::IntPtr, speed: __il::ByRef<crate::UnityEngine::Vector3>) -> bool;
            inst fn _ctor() = ".ctor";
            inst fn get_center() -> crate::UnityEngine::Vector3;
            static fn get_center_Injected(_unity_self: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::Vector3>);
            inst fn get_collisionFlags() -> crate::UnityEngine::CollisionFlags;
            static fn get_collisionFlags_Injected(_unity_self: crate::System::IntPtr) -> crate::UnityEngine::CollisionFlags;
            inst fn get_detectCollisions() -> bool;
            static fn get_detectCollisions_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_enableOverlapRecovery() -> bool;
            static fn get_enableOverlapRecovery_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_height() -> f32;
            static fn get_height_Injected(_unity_self: crate::System::IntPtr) -> f32;
            inst fn get_isGrounded() -> bool;
            static fn get_isGrounded_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_isSupported() -> bool;
            static fn get_isSupported_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_minMoveDistance() -> f32;
            static fn get_minMoveDistance_Injected(_unity_self: crate::System::IntPtr) -> f32;
            inst fn get_radius() -> f32;
            static fn get_radius_Injected(_unity_self: crate::System::IntPtr) -> f32;
            inst fn get_skinWidth() -> f32;
            static fn get_skinWidth_Injected(_unity_self: crate::System::IntPtr) -> f32;
            inst fn get_slopeLimit() -> f32;
            static fn get_slopeLimit_Injected(_unity_self: crate::System::IntPtr) -> f32;
            inst fn get_stepOffset() -> f32;
            static fn get_stepOffset_Injected(_unity_self: crate::System::IntPtr) -> f32;
            inst fn get_velocity() -> crate::UnityEngine::Vector3;
            static fn get_velocity_Injected(_unity_self: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::Vector3>);
            inst fn set_center(value: crate::UnityEngine::Vector3);
            static fn set_center_Injected(_unity_self: crate::System::IntPtr, value: __il::ByRef<crate::UnityEngine::Vector3>);
            inst fn set_detectCollisions(value: bool);
            static fn set_detectCollisions_Injected(_unity_self: crate::System::IntPtr, value: bool);
            inst fn set_enableOverlapRecovery(value: bool);
            static fn set_enableOverlapRecovery_Injected(_unity_self: crate::System::IntPtr, value: bool);
            inst fn set_height(value: f32);
            static fn set_height_Injected(_unity_self: crate::System::IntPtr, value: f32);
            inst fn set_minMoveDistance(value: f32);
            static fn set_minMoveDistance_Injected(_unity_self: crate::System::IntPtr, value: f32);
            inst fn set_radius(value: f32);
            static fn set_radius_Injected(_unity_self: crate::System::IntPtr, value: f32);
            inst fn set_skinWidth(value: f32);
            static fn set_skinWidth_Injected(_unity_self: crate::System::IntPtr, value: f32);
            inst fn set_slopeLimit(value: f32);
            static fn set_slopeLimit_Injected(_unity_self: crate::System::IntPtr, value: f32);
            inst fn set_stepOffset(value: f32);
            static fn set_stepOffset_Injected(_unity_self: crate::System::IntPtr, value: f32);
        }
    }
}
