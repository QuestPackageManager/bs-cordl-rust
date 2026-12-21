use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OculusVRHelper")]
cordl_type! {
    #[il2cpp("", "OculusVRHelper", feature = "OculusVRHelper")]
    class OculusVRHelper: crate::UnityEngine::MonoBehaviour {
        implements {
            crate::GlobalNamespace::IVRPlatformHelper,
            crate::GlobalNamespace::IVerboseLogger,
        }
        fields {
            pub inputFocusWasCapturedEvent: __il::Gc<crate::System::Action>,
            pub inputFocusWasReleasedEvent: __il::Gc<crate::System::Action>,
            pub vrFocusWasCapturedEvent: __il::Gc<crate::System::Action>,
            pub vrFocusWasReleasedEvent: __il::Gc<crate::System::Action>,
            pub hmdUnmountedEvent: __il::Gc<crate::System::Action>,
            pub hmdMountedEvent: __il::Gc<crate::System::Action>,
            pub controllersDidChangeReferenceEvent: __il::Gc<crate::System::Action>,
            pub controllersDidDisconnectEvent: __il::Gc<crate::System::Action>,
            pub _hasInputFocus: bool,
            pub _hasVrFocus: bool,
            pub _userPresent: bool,
            pub _lastButtonMenuButtonDownFrame: i32,
            pub _leftControllerConnected: bool,
            pub _rightControllerConnected: bool,
            pub _disabledEventSystem: __il::Gc<crate::UnityEngine::EventSystems::EventSystem>,
        }
        consts {
            kHorizontalLeftHand: &'static str = "HorizontalLeftHand";
            kHorizontalRightHand: &'static str = "HorizontalRightHand";
            kVerticalLeftHand: &'static str = "VerticalLeftHand";
            kVerticalRightHand: &'static str = "VerticalRightHand";
        }
        methods {
            inst fn DisableEventSystem();
            inst fn EnableEventSystem();
            inst fn FixedUpdate();
            inst fn GetAnyJoystickMaxAxis() -> crate::UnityEngine::Vector2;
            inst fn GetInteractionProfile(node: crate::UnityEngine::XR::XRNode) -> crate::GlobalNamespace::OVRInput_InteractionProfile;
            inst fn GetMenuButton() -> bool;
            inst fn GetMenuButtonDown() -> bool;
            inst fn GetNodePose(nodeType: crate::UnityEngine::XR::XRNode, idx: i32, pos: __il::ByRefMut<crate::UnityEngine::Vector3>, rot: __il::ByRefMut<crate::UnityEngine::Quaternion>) -> bool;
            inst fn GetRootPositionOffsetForLegacyNodePose(node: crate::UnityEngine::XR::XRNode) -> crate::UnityEngine::Pose;
            inst fn GetThumbstickValue(node: crate::UnityEngine::XR::XRNode) -> crate::UnityEngine::Vector2;
            inst fn GetTriggerValue(node: crate::UnityEngine::XR::XRNode) -> f32;
            inst fn IsAdvancedHapticsSupported(node: crate::UnityEngine::XR::XRNode) -> bool;
            inst fn LateUpdate();
            ctor fn New();
            inst fn RefreshControllersReference();
            inst fn StopHaptics(node: crate::UnityEngine::XR::XRNode);
            inst fn TriggerHapticPulse(node: crate::UnityEngine::XR::XRNode, duration: f32, strength: f32, frequency: f32);
            inst fn TryGetLegacyPoseOffsetForNode(node: crate::UnityEngine::XR::XRNode, position: __il::ByRefMut<crate::UnityEngine::Vector3>, rotation: __il::ByRefMut<crate::UnityEngine::Vector3>) -> bool;
            inst fn TryGetPoseOffsetForNode(node: crate::UnityEngine::XR::XRNode, poseOffset: __il::ByRefMut<crate::UnityEngine::Pose>) -> bool;
            inst fn Update();
            static fn XRNodeToOVRNode(node: crate::UnityEngine::XR::XRNode) -> crate::GlobalNamespace::OVRPlugin_Node;
            inst fn _ctor() = ".ctor";
            inst fn add_controllersDidChangeReferenceEvent(value: __il::Gc<crate::System::Action>);
            inst fn add_controllersDidDisconnectEvent(value: __il::Gc<crate::System::Action>);
            inst fn add_hmdMountedEvent(value: __il::Gc<crate::System::Action>);
            inst fn add_hmdUnmountedEvent(value: __il::Gc<crate::System::Action>);
            inst fn add_inputFocusWasCapturedEvent(value: __il::Gc<crate::System::Action>);
            inst fn add_inputFocusWasReleasedEvent(value: __il::Gc<crate::System::Action>);
            inst fn add_vrFocusWasCapturedEvent(value: __il::Gc<crate::System::Action>);
            inst fn add_vrFocusWasReleasedEvent(value: __il::Gc<crate::System::Action>);
            inst fn get__isOVRManagerPresent() -> bool;
            inst fn get_hasInputFocus() -> bool;
            inst fn get_hasVrFocus() -> bool;
            inst fn get_isAlwaysWireless() -> bool;
            inst fn get_loggerPrefix() -> __il::Gc<__il::Il2CppString>;
            inst fn get_vrPlatformSDK() -> crate::GlobalNamespace::VRPlatformSDK;
            inst fn remove_controllersDidChangeReferenceEvent(value: __il::Gc<crate::System::Action>);
            inst fn remove_controllersDidDisconnectEvent(value: __il::Gc<crate::System::Action>);
            inst fn remove_hmdMountedEvent(value: __il::Gc<crate::System::Action>);
            inst fn remove_hmdUnmountedEvent(value: __il::Gc<crate::System::Action>);
            inst fn remove_inputFocusWasCapturedEvent(value: __il::Gc<crate::System::Action>);
            inst fn remove_inputFocusWasReleasedEvent(value: __il::Gc<crate::System::Action>);
            inst fn remove_vrFocusWasCapturedEvent(value: __il::Gc<crate::System::Action>);
            inst fn remove_vrFocusWasReleasedEvent(value: __il::Gc<crate::System::Action>);
        }
    }
}
