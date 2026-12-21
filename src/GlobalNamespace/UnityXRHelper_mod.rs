use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityXRHelper")]
cordl_type! {
    #[il2cpp("", "UnityXRHelper", feature = "UnityXRHelper")]
    class UnityXRHelper: crate::UnityEngine::MonoBehaviour {
        implements {
            crate::GlobalNamespace::IVRPlatformHelper,
            crate::GlobalNamespace::IVerboseLogger,
        }
        fields {
            pub _leftControllerConfiguration: __il::Gc<crate::GlobalNamespace::ControllerConfiguration>,
            pub _rightControllerConfiguration: __il::Gc<crate::GlobalNamespace::ControllerConfiguration>,
            pub _userPresenceActionReference: __il::Gc<crate::UnityEngine::InputSystem::InputActionReference>,
            pub _headPositionActionReference: __il::Gc<crate::UnityEngine::InputSystem::InputActionReference>,
            pub _headOrientationActionReference: __il::Gc<crate::UnityEngine::InputSystem::InputActionReference>,
            pub _pauseGameActionReference: __il::Gc<crate::UnityEngine::InputSystem::InputActionReference>,
            pub inputFocusWasCapturedEvent: __il::Gc<crate::System::Action>,
            pub inputFocusWasReleasedEvent: __il::Gc<crate::System::Action>,
            pub vrFocusWasCapturedEvent: __il::Gc<crate::System::Action>,
            pub vrFocusWasReleasedEvent: __il::Gc<crate::System::Action>,
            pub hmdUnmountedEvent: __il::Gc<crate::System::Action>,
            pub hmdMountedEvent: __il::Gc<crate::System::Action>,
            pub controllersDidChangeReferenceEvent: __il::Gc<crate::System::Action>,
            pub controllersDidDisconnectEvent: __il::Gc<crate::System::Action>,
            pub _hasVrFocus_k__BackingField: bool,
            pub _leftController: __il::Gc<crate::GlobalNamespace::UnityXRController>,
            pub _rightController: __il::Gc<crate::GlobalNamespace::UnityXRController>,
            pub _headPositionAction: __il::Gc<crate::UnityEngine::InputSystem::InputAction>,
            pub _headOrientationAction: __il::Gc<crate::UnityEngine::InputSystem::InputAction>,
            pub _pauseGameAction: __il::Gc<crate::UnityEngine::InputSystem::InputAction>,
            pub _userPresence: bool,
            pub _hasInputFocus: bool,
            pub _isPausePressed: bool,
            pub _wasPausePressedThisFrame: bool,
        }
        methods {
            inst fn GetAnyJoystickMaxAxis() -> crate::UnityEngine::Vector2;
            inst fn GetControllerFromNode(node: crate::UnityEngine::XR::XRNode) -> __il::Gc<crate::GlobalNamespace::UnityXRController>;
            inst fn GetMenuButton() -> bool;
            inst fn GetMenuButtonDown() -> bool;
            inst fn GetNodePose(nodeType: crate::UnityEngine::XR::XRNode, id: i32, pos: __il::ByRefMut<crate::UnityEngine::Vector3>, rot: __il::ByRefMut<crate::UnityEngine::Quaternion>) -> bool;
            inst fn GetRootPositionOffsetForLegacyNodePose(node: crate::UnityEngine::XR::XRNode) -> crate::UnityEngine::Pose;
            inst fn GetThumbstickValue(node: crate::UnityEngine::XR::XRNode) -> crate::UnityEngine::Vector2;
            inst fn GetTriggerValue(node: crate::UnityEngine::XR::XRNode) -> f32;
            inst fn HandleBoundaryChanged(inputSystem: __il::Gc<crate::UnityEngine::XR::XRInputSubsystem>);
            inst fn HandleNewXRNode(state: crate::UnityEngine::XR::XRNodeState);
            inst fn HandlePauseGameCancelled(context: crate::UnityEngine::InputSystem::InputAction_CallbackContext);
            inst fn HandlePauseGamePerformed(context: crate::UnityEngine::InputSystem::InputAction_CallbackContext);
            inst fn HandleRemovedXRNode(state: crate::UnityEngine::XR::XRNodeState);
            inst fn HandleTrackingOriginUpdated(inputSystem: __il::Gc<crate::UnityEngine::XR::XRInputSubsystem>);
            inst fn IsAdvancedHapticsSupported(node: crate::UnityEngine::XR::XRNode) -> bool;
            inst fn LateUpdate();
            ctor fn New();
            inst fn OnApplicationPause(pauseStatus: bool);
            inst fn OnDestroy();
            inst fn ReadHeadPose(pos: __il::ByRefMut<crate::UnityEngine::Vector3>, rot: __il::ByRefMut<crate::UnityEngine::Quaternion>);
            inst fn RefreshControllersReference();
            inst fn SetInputFocus(newInputFocus: bool);
            inst fn SetUserPresence(newUserPresence: bool);
            inst fn Start();
            inst fn StopHaptics(node: crate::UnityEngine::XR::XRNode);
            inst fn TriggerHapticPulse(node: crate::UnityEngine::XR::XRNode, duration: f32, strength: f32, frequency: f32);
            inst fn TryGetLegacyPoseOffsetForNode(node: crate::UnityEngine::XR::XRNode, position: __il::ByRefMut<crate::UnityEngine::Vector3>, rotation: __il::ByRefMut<crate::UnityEngine::Vector3>) -> bool;
            inst fn TryGetPoseOffsetForNode(node: crate::UnityEngine::XR::XRNode, poseOffset: __il::ByRefMut<crate::UnityEngine::Pose>) -> bool;
            inst fn Update();
            inst fn UpdateManufacturerOnNode(node: crate::UnityEngine::XR::XRNode);
            inst fn UpdateUserPresence();
            inst fn _ctor() = ".ctor";
            inst fn add_controllersDidChangeReferenceEvent(value: __il::Gc<crate::System::Action>);
            inst fn add_controllersDidDisconnectEvent(value: __il::Gc<crate::System::Action>);
            inst fn add_hmdMountedEvent(value: __il::Gc<crate::System::Action>);
            inst fn add_hmdUnmountedEvent(value: __il::Gc<crate::System::Action>);
            inst fn add_inputFocusWasCapturedEvent(value: __il::Gc<crate::System::Action>);
            inst fn add_inputFocusWasReleasedEvent(value: __il::Gc<crate::System::Action>);
            inst fn add_vrFocusWasCapturedEvent(value: __il::Gc<crate::System::Action>);
            inst fn add_vrFocusWasReleasedEvent(value: __il::Gc<crate::System::Action>);
            inst fn get_hasInputFocus() -> bool;
            inst fn get_hasVrFocus() -> bool;
            inst fn get_isAlwaysWireless() -> bool;
            inst fn get_leftController() -> __il::Gc<crate::GlobalNamespace::UnityXRController>;
            inst fn get_loggerPrefix() -> __il::Gc<__il::Il2CppString>;
            inst fn get_rightController() -> __il::Gc<crate::GlobalNamespace::UnityXRController>;
            inst fn get_vrPlatformSDK() -> crate::GlobalNamespace::VRPlatformSDK;
            inst fn remove_controllersDidChangeReferenceEvent(value: __il::Gc<crate::System::Action>);
            inst fn remove_controllersDidDisconnectEvent(value: __il::Gc<crate::System::Action>);
            inst fn remove_hmdMountedEvent(value: __il::Gc<crate::System::Action>);
            inst fn remove_hmdUnmountedEvent(value: __il::Gc<crate::System::Action>);
            inst fn remove_inputFocusWasCapturedEvent(value: __il::Gc<crate::System::Action>);
            inst fn remove_inputFocusWasReleasedEvent(value: __il::Gc<crate::System::Action>);
            inst fn remove_vrFocusWasCapturedEvent(value: __il::Gc<crate::System::Action>);
            inst fn remove_vrFocusWasReleasedEvent(value: __il::Gc<crate::System::Action>);
            inst fn set_hasVrFocus(value: bool);
        }
    }
}
