use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+HingeJoint")]
cordl_type! {
    #[il2cpp("UnityEngine", "HingeJoint", feature = "UnityEngine+HingeJoint")]
    class HingeJoint: crate::UnityEngine::Joint, marker = UnityObject {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_angle() -> f32;
            static fn get_angle_Injected(_unity_self: crate::System::IntPtr) -> f32;
            inst fn get_extendedLimits() -> bool;
            static fn get_extendedLimits_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_limits() -> crate::UnityEngine::JointLimits;
            static fn get_limits_Injected(_unity_self: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::JointLimits>);
            inst fn get_motor() -> crate::UnityEngine::JointMotor;
            static fn get_motor_Injected(_unity_self: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::JointMotor>);
            inst fn get_spring() -> crate::UnityEngine::JointSpring;
            static fn get_spring_Injected(_unity_self: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::JointSpring>);
            inst fn get_useAcceleration() -> bool;
            static fn get_useAcceleration_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_useLimits() -> bool;
            static fn get_useLimits_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_useMotor() -> bool;
            static fn get_useMotor_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_useSpring() -> bool;
            static fn get_useSpring_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_velocity() -> f32;
            static fn get_velocity_Injected(_unity_self: crate::System::IntPtr) -> f32;
            inst fn set_extendedLimits(value: bool);
            static fn set_extendedLimits_Injected(_unity_self: crate::System::IntPtr, value: bool);
            inst fn set_limits(value: crate::UnityEngine::JointLimits);
            static fn set_limits_Injected(_unity_self: crate::System::IntPtr, value: __il::ByRef<crate::UnityEngine::JointLimits>);
            inst fn set_motor(value: crate::UnityEngine::JointMotor);
            static fn set_motor_Injected(_unity_self: crate::System::IntPtr, value: __il::ByRef<crate::UnityEngine::JointMotor>);
            inst fn set_spring(value: crate::UnityEngine::JointSpring);
            static fn set_spring_Injected(_unity_self: crate::System::IntPtr, value: __il::ByRef<crate::UnityEngine::JointSpring>);
            inst fn set_useAcceleration(value: bool);
            static fn set_useAcceleration_Injected(_unity_self: crate::System::IntPtr, value: bool);
            inst fn set_useLimits(value: bool);
            static fn set_useLimits_Injected(_unity_self: crate::System::IntPtr, value: bool);
            inst fn set_useMotor(value: bool);
            static fn set_useMotor_Injected(_unity_self: crate::System::IntPtr, value: bool);
            inst fn set_useSpring(value: bool);
            static fn set_useSpring_Injected(_unity_self: crate::System::IntPtr, value: bool);
        }
    }
}
