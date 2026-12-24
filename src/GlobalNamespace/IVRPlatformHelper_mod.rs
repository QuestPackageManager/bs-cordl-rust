use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IVRPlatformHelper")]
cordl_type! {
    #[il2cpp("", "IVRPlatformHelper", feature = "IVRPlatformHelper")]
    interface IVRPlatformHelper, contract = IVRPlatformHelper_Methods {
        methods {
            virtual(6) fn GetAnyJoystickMaxAxis() -> crate::UnityEngine::Vector2;
            virtual(10) fn GetMenuButton() -> bool;
            virtual(11) fn GetMenuButtonDown() -> bool;
            virtual(3) fn GetNodePose(nodeType: crate::UnityEngine::XR::XRNode, idx: i32, pos: __il::ByRefMut<crate::UnityEngine::Vector3>, rot: __il::ByRefMut<crate::UnityEngine::Quaternion>) -> bool;
            virtual(4) fn GetRootPositionOffsetForLegacyNodePose(node: crate::UnityEngine::XR::XRNode) -> crate::UnityEngine::Pose;
            virtual(8) fn GetThumbstickValue(node: crate::UnityEngine::XR::XRNode) -> crate::UnityEngine::Vector2;
            virtual(7) fn GetTriggerValue(node: crate::UnityEngine::XR::XRNode) -> f32;
            virtual(9) fn IsAdvancedHapticsSupported(node: crate::UnityEngine::XR::XRNode) -> bool;
            virtual(1) fn StopHaptics(node: crate::UnityEngine::XR::XRNode);
            virtual(0) fn TriggerHapticPulse(node: crate::UnityEngine::XR::XRNode, duration: f32, strength: f32, frequency: f32);
            virtual(5) fn TryGetLegacyPoseOffsetForNode(node: crate::UnityEngine::XR::XRNode, position: __il::ByRefMut<crate::UnityEngine::Vector3>, rotation: __il::ByRefMut<crate::UnityEngine::Vector3>) -> bool;
            virtual(2) fn TryGetPoseOffsetForNode(node: crate::UnityEngine::XR::XRNode, poseOffset: __il::ByRefMut<crate::UnityEngine::Pose>) -> bool;
        }
    }
}
