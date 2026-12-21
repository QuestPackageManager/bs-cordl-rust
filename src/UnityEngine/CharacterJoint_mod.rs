use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+CharacterJoint")]
cordl_type! {
    #[il2cpp("UnityEngine", "CharacterJoint", feature = "UnityEngine+CharacterJoint")]
    class CharacterJoint: crate::UnityEngine::Joint {
        fields {
            pub targetRotation: crate::UnityEngine::Quaternion,
            pub targetAngularVelocity: crate::UnityEngine::Vector3,
            pub rotationDrive: crate::UnityEngine::JointDrive,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_enableProjection() -> bool;
            static fn get_enableProjection_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_highTwistLimit() -> crate::UnityEngine::SoftJointLimit;
            static fn get_highTwistLimit_Injected(_unity_self: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::SoftJointLimit>);
            inst fn get_lowTwistLimit() -> crate::UnityEngine::SoftJointLimit;
            static fn get_lowTwistLimit_Injected(_unity_self: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::SoftJointLimit>);
            inst fn get_projectionAngle() -> f32;
            static fn get_projectionAngle_Injected(_unity_self: crate::System::IntPtr) -> f32;
            inst fn get_projectionDistance() -> f32;
            static fn get_projectionDistance_Injected(_unity_self: crate::System::IntPtr) -> f32;
            inst fn get_swing1Limit() -> crate::UnityEngine::SoftJointLimit;
            static fn get_swing1Limit_Injected(_unity_self: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::SoftJointLimit>);
            inst fn get_swing2Limit() -> crate::UnityEngine::SoftJointLimit;
            static fn get_swing2Limit_Injected(_unity_self: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::SoftJointLimit>);
            inst fn get_swingAxis() -> crate::UnityEngine::Vector3;
            static fn get_swingAxis_Injected(_unity_self: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::Vector3>);
            inst fn get_swingLimitSpring() -> crate::UnityEngine::SoftJointLimitSpring;
            static fn get_swingLimitSpring_Injected(_unity_self: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::SoftJointLimitSpring>);
            inst fn get_twistLimitSpring() -> crate::UnityEngine::SoftJointLimitSpring;
            static fn get_twistLimitSpring_Injected(_unity_self: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::SoftJointLimitSpring>);
            inst fn set_enableProjection(value: bool);
            static fn set_enableProjection_Injected(_unity_self: crate::System::IntPtr, value: bool);
            inst fn set_highTwistLimit(value: crate::UnityEngine::SoftJointLimit);
            static fn set_highTwistLimit_Injected(_unity_self: crate::System::IntPtr, value: __il::ByRef<crate::UnityEngine::SoftJointLimit>);
            inst fn set_lowTwistLimit(value: crate::UnityEngine::SoftJointLimit);
            static fn set_lowTwistLimit_Injected(_unity_self: crate::System::IntPtr, value: __il::ByRef<crate::UnityEngine::SoftJointLimit>);
            inst fn set_projectionAngle(value: f32);
            static fn set_projectionAngle_Injected(_unity_self: crate::System::IntPtr, value: f32);
            inst fn set_projectionDistance(value: f32);
            static fn set_projectionDistance_Injected(_unity_self: crate::System::IntPtr, value: f32);
            inst fn set_swing1Limit(value: crate::UnityEngine::SoftJointLimit);
            static fn set_swing1Limit_Injected(_unity_self: crate::System::IntPtr, value: __il::ByRef<crate::UnityEngine::SoftJointLimit>);
            inst fn set_swing2Limit(value: crate::UnityEngine::SoftJointLimit);
            static fn set_swing2Limit_Injected(_unity_self: crate::System::IntPtr, value: __il::ByRef<crate::UnityEngine::SoftJointLimit>);
            inst fn set_swingAxis(value: crate::UnityEngine::Vector3);
            static fn set_swingAxis_Injected(_unity_self: crate::System::IntPtr, value: __il::ByRef<crate::UnityEngine::Vector3>);
            inst fn set_swingLimitSpring(value: crate::UnityEngine::SoftJointLimitSpring);
            static fn set_swingLimitSpring_Injected(_unity_self: crate::System::IntPtr, value: __il::ByRef<crate::UnityEngine::SoftJointLimitSpring>);
            inst fn set_twistLimitSpring(value: crate::UnityEngine::SoftJointLimitSpring);
            static fn set_twistLimitSpring_Injected(_unity_self: crate::System::IntPtr, value: __il::ByRef<crate::UnityEngine::SoftJointLimitSpring>);
        }
    }
}
