use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IVRPlatformHelper")]
cordl_type! {
    #[il2cpp("", "IVRPlatformHelper", feature = "IVRPlatformHelper")]
    interface IVRPlatformHelper {
        methods {
            virtual(26) fn GetAnyJoystickMaxAxis() -> crate::UnityEngine::Vector2;
            virtual(30) fn GetMenuButton() -> bool;
            virtual(31) fn GetMenuButtonDown() -> bool;
            virtual(23) fn GetNodePose(nodeType: crate::UnityEngine::XR::XRNode, idx: i32, pos: __il::ByRefMut<crate::UnityEngine::Vector3>, rot: __il::ByRefMut<crate::UnityEngine::Quaternion>) -> bool;
            virtual(24) fn GetRootPositionOffsetForLegacyNodePose(node: crate::UnityEngine::XR::XRNode) -> crate::UnityEngine::Pose;
            virtual(28) fn GetThumbstickValue(node: crate::UnityEngine::XR::XRNode) -> crate::UnityEngine::Vector2;
            virtual(27) fn GetTriggerValue(node: crate::UnityEngine::XR::XRNode) -> f32;
            virtual(29) fn IsAdvancedHapticsSupported(node: crate::UnityEngine::XR::XRNode) -> bool;
            virtual(32) fn RefreshControllersReference();
            virtual(21) fn StopHaptics(node: crate::UnityEngine::XR::XRNode);
            virtual(20) fn TriggerHapticPulse(node: crate::UnityEngine::XR::XRNode, duration: f32, strength: f32, frequency: f32);
            virtual(25) fn TryGetLegacyPoseOffsetForNode(node: crate::UnityEngine::XR::XRNode, position: __il::ByRefMut<crate::UnityEngine::Vector3>, rotation: __il::ByRefMut<crate::UnityEngine::Vector3>) -> bool;
            virtual(22) fn TryGetPoseOffsetForNode(node: crate::UnityEngine::XR::XRNode, poseOffset: __il::ByRefMut<crate::UnityEngine::Pose>) -> bool;
            virtual(12) fn add_controllersDidChangeReferenceEvent(value: __il::Gc<crate::System::Action>);
            virtual(14) fn add_controllersDidDisconnectEvent(value: __il::Gc<crate::System::Action>);
            virtual(10) fn add_hmdMountedEvent(value: __il::Gc<crate::System::Action>);
            virtual(8) fn add_hmdUnmountedEvent(value: __il::Gc<crate::System::Action>);
            virtual(0) fn add_inputFocusWasCapturedEvent(value: __il::Gc<crate::System::Action>);
            virtual(2) fn add_inputFocusWasReleasedEvent(value: __il::Gc<crate::System::Action>);
            virtual(4) fn add_vrFocusWasCapturedEvent(value: __il::Gc<crate::System::Action>);
            virtual(6) fn add_vrFocusWasReleasedEvent(value: __il::Gc<crate::System::Action>);
            virtual(16) fn get_hasInputFocus() -> bool;
            virtual(17) fn get_hasVrFocus() -> bool;
            virtual(18) fn get_isAlwaysWireless() -> bool;
            virtual(19) fn get_vrPlatformSDK() -> crate::GlobalNamespace::VRPlatformSDK;
            virtual(13) fn remove_controllersDidChangeReferenceEvent(value: __il::Gc<crate::System::Action>);
            virtual(15) fn remove_controllersDidDisconnectEvent(value: __il::Gc<crate::System::Action>);
            virtual(11) fn remove_hmdMountedEvent(value: __il::Gc<crate::System::Action>);
            virtual(9) fn remove_hmdUnmountedEvent(value: __il::Gc<crate::System::Action>);
            virtual(1) fn remove_inputFocusWasCapturedEvent(value: __il::Gc<crate::System::Action>);
            virtual(3) fn remove_inputFocusWasReleasedEvent(value: __il::Gc<crate::System::Action>);
            virtual(5) fn remove_vrFocusWasCapturedEvent(value: __il::Gc<crate::System::Action>);
            virtual(7) fn remove_vrFocusWasReleasedEvent(value: __il::Gc<crate::System::Action>);
        }
    }
}
