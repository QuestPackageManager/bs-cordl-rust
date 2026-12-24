use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRInput")]
cordl_type! {
    #[il2cpp("", "OVRInput", feature = "OVRInput")]
    class OVRInput: __il::Il2CppObject {
        types {
            #[cfg(feature = "OVRInput+Axis1D")]
            pub Axis1D = crate::GlobalNamespace::OVRInput_Axis1D;
            #[cfg(feature = "OVRInput+Axis2D")]
            pub Axis2D = crate::GlobalNamespace::OVRInput_Axis2D;
            #[cfg(feature = "OVRInput+Button")]
            pub Button = crate::GlobalNamespace::OVRInput_Button;
            #[cfg(feature = "OVRInput+Controller")]
            pub Controller = crate::GlobalNamespace::OVRInput_Controller;
            #[cfg(feature = "OVRInput+ControllerInHandState")]
            pub ControllerInHandState = crate::GlobalNamespace::OVRInput_ControllerInHandState;
            #[cfg(feature = "OVRInput+Hand")]
            pub Hand = crate::GlobalNamespace::OVRInput_Hand;
            #[cfg(feature = "OVRInput+Handedness")]
            pub Handedness = crate::GlobalNamespace::OVRInput_Handedness;
            #[cfg(feature = "OVRInput+HapticInfo")]
            pub HapticInfo = crate::GlobalNamespace::OVRInput_HapticInfo;
            #[cfg(feature = "OVRInput+HapticsAmplitudeEnvelopeVibration")]
            pub HapticsAmplitudeEnvelopeVibration = crate::GlobalNamespace::OVRInput_HapticsAmplitudeEnvelopeVibration;
            #[cfg(feature = "OVRInput+HapticsLocation")]
            pub HapticsLocation = crate::GlobalNamespace::OVRInput_HapticsLocation;
            #[cfg(feature = "OVRInput+HapticsPcmVibration")]
            pub HapticsPcmVibration = crate::GlobalNamespace::OVRInput_HapticsPcmVibration;
            #[cfg(feature = "OVRInput+InputDeviceShowState")]
            pub InputDeviceShowState = crate::GlobalNamespace::OVRInput_InputDeviceShowState;
            #[cfg(feature = "OVRInput+InteractionProfile")]
            pub InteractionProfile = crate::GlobalNamespace::OVRInput_InteractionProfile;
            #[cfg(feature = "OVRInput+NearTouch")]
            pub NearTouch = crate::GlobalNamespace::OVRInput_NearTouch;
            #[cfg(feature = "OVRInput+OVRControllerBase")]
            pub OVRControllerBase = crate::GlobalNamespace::OVRInput_OVRControllerBase;
            #[cfg(feature = "OVRInput+OVRControllerGamepadAndroid")]
            pub OVRControllerGamepadAndroid = crate::GlobalNamespace::OVRInput_OVRControllerGamepadAndroid;
            #[cfg(feature = "OVRInput+OVRControllerGamepadPC")]
            pub OVRControllerGamepadPC = crate::GlobalNamespace::OVRInput_OVRControllerGamepadPC;
            #[cfg(feature = "OVRInput+OVRControllerHands")]
            pub OVRControllerHands = crate::GlobalNamespace::OVRInput_OVRControllerHands;
            #[cfg(feature = "OVRInput+OVRControllerLHand")]
            pub OVRControllerLHand = crate::GlobalNamespace::OVRInput_OVRControllerLHand;
            #[cfg(feature = "OVRInput+OVRControllerLTouch")]
            pub OVRControllerLTouch = crate::GlobalNamespace::OVRInput_OVRControllerLTouch;
            #[cfg(feature = "OVRInput+OVRControllerRHand")]
            pub OVRControllerRHand = crate::GlobalNamespace::OVRInput_OVRControllerRHand;
            #[cfg(feature = "OVRInput+OVRControllerRTouch")]
            pub OVRControllerRTouch = crate::GlobalNamespace::OVRInput_OVRControllerRTouch;
            #[cfg(feature = "OVRInput+OVRControllerRemote")]
            pub OVRControllerRemote = crate::GlobalNamespace::OVRInput_OVRControllerRemote;
            #[cfg(feature = "OVRInput+OVRControllerTouch")]
            pub OVRControllerTouch = crate::GlobalNamespace::OVRInput_OVRControllerTouch;
            #[cfg(feature = "OVRInput+OpenVRButton")]
            pub OpenVRButton = crate::GlobalNamespace::OVRInput_OpenVRButton;
            #[cfg(feature = "OVRInput+OpenVRController")]
            pub OpenVRController = crate::GlobalNamespace::OVRInput_OpenVRController;
            #[cfg(feature = "OVRInput+OpenVRControllerDetails")]
            pub OpenVRControllerDetails = crate::GlobalNamespace::OVRInput_OpenVRControllerDetails;
            #[cfg(feature = "OVRInput+RawAxis1D")]
            pub RawAxis1D = crate::GlobalNamespace::OVRInput_RawAxis1D;
            #[cfg(feature = "OVRInput+RawAxis2D")]
            pub RawAxis2D = crate::GlobalNamespace::OVRInput_RawAxis2D;
            #[cfg(feature = "OVRInput+RawButton")]
            pub RawButton = crate::GlobalNamespace::OVRInput_RawButton;
            #[cfg(feature = "OVRInput+RawNearTouch")]
            pub RawNearTouch = crate::GlobalNamespace::OVRInput_RawNearTouch;
            #[cfg(feature = "OVRInput+RawTouch")]
            pub RawTouch = crate::GlobalNamespace::OVRInput_RawTouch;
            #[cfg(feature = "OVRInput+Touch")]
            pub Touch = crate::GlobalNamespace::OVRInput_Touch;
        }
        methods {
            static fn AreHandPosesGeneratedByControllerData(stepId: crate::GlobalNamespace::OVRPlugin_Step, hand: crate::GlobalNamespace::OVRInput_Hand) -> bool;
            static fn CalculateAbsMax_Vector2_Vector2_0(a: crate::UnityEngine::Vector2, b: crate::UnityEngine::Vector2) -> crate::UnityEngine::Vector2 = "CalculateAbsMax";
            static fn CalculateAbsMax_f32_f32_1(a: f32, b: f32) -> f32 = "CalculateAbsMax";
            static fn CalculateDeadzone_Vector2_0(a: crate::UnityEngine::Vector2, deadzone: f32) -> crate::UnityEngine::Vector2 = "CalculateDeadzone";
            static fn CalculateDeadzone_f32_1(a: f32, deadzone: f32) -> f32 = "CalculateDeadzone";
            static fn DisableSimultaneousHandsAndControllers() -> bool;
            static fn EnableSimultaneousHandsAndControllers() -> bool;
            static fn FixedUpdate();
            static fn GetActiveController() -> crate::GlobalNamespace::OVRInput_Controller;
            static fn GetActiveControllerForHand(handedness: crate::GlobalNamespace::OVRInput_Handedness) -> crate::GlobalNamespace::OVRInput_Controller;
            static fn GetConnectedControllers() -> crate::GlobalNamespace::OVRInput_Controller;
            static fn GetControllerBatteryPercentRemaining(controllerMask: crate::GlobalNamespace::OVRInput_Controller) -> u8;
            static fn GetControllerIsInHandState(hand: crate::GlobalNamespace::OVRInput_Hand) -> crate::GlobalNamespace::OVRInput_ControllerInHandState;
            static fn GetControllerOrientationTracked(controllerType: crate::GlobalNamespace::OVRInput_Controller) -> bool;
            static fn GetControllerOrientationValid(controllerType: crate::GlobalNamespace::OVRInput_Controller) -> bool;
            static fn GetControllerPositionTracked(controllerType: crate::GlobalNamespace::OVRInput_Controller) -> bool;
            static fn GetControllerPositionValid(controllerType: crate::GlobalNamespace::OVRInput_Controller) -> bool;
            static fn GetControllerSampleRateHz(controllerMask: crate::GlobalNamespace::OVRInput_Controller) -> f32;
            static fn GetCurrentInteractionProfile(hand: crate::GlobalNamespace::OVRInput_Hand) -> crate::GlobalNamespace::OVRInput_InteractionProfile;
            static fn GetDominantHand() -> crate::GlobalNamespace::OVRInput_Handedness;
            static fn GetDown_OVRInput_Button0(virtualMask: crate::GlobalNamespace::OVRInput_Button, controllerMask: crate::GlobalNamespace::OVRInput_Controller) -> bool = "GetDown";
            static fn GetDown_OVRInput_NearTouch4(virtualMask: crate::GlobalNamespace::OVRInput_NearTouch, controllerMask: crate::GlobalNamespace::OVRInput_Controller) -> bool = "GetDown";
            static fn GetDown_OVRInput_RawButton1(rawMask: crate::GlobalNamespace::OVRInput_RawButton, controllerMask: crate::GlobalNamespace::OVRInput_Controller) -> bool = "GetDown";
            static fn GetDown_OVRInput_RawNearTouch5(rawMask: crate::GlobalNamespace::OVRInput_RawNearTouch, controllerMask: crate::GlobalNamespace::OVRInput_Controller) -> bool = "GetDown";
            static fn GetDown_OVRInput_RawTouch3(rawMask: crate::GlobalNamespace::OVRInput_RawTouch, controllerMask: crate::GlobalNamespace::OVRInput_Controller) -> bool = "GetDown";
            static fn GetDown_OVRInput_Touch2(virtualMask: crate::GlobalNamespace::OVRInput_Touch, controllerMask: crate::GlobalNamespace::OVRInput_Controller) -> bool = "GetDown";
            static fn GetLocalControllerAcceleration(controllerType: crate::GlobalNamespace::OVRInput_Controller) -> crate::UnityEngine::Vector3;
            static fn GetLocalControllerAngularAcceleration(controllerType: crate::GlobalNamespace::OVRInput_Controller) -> crate::UnityEngine::Vector3;
            static fn GetLocalControllerAngularVelocity(controllerType: crate::GlobalNamespace::OVRInput_Controller) -> crate::UnityEngine::Vector3;
            static fn GetLocalControllerPosition(controllerType: crate::GlobalNamespace::OVRInput_Controller) -> crate::UnityEngine::Vector3;
            static fn GetLocalControllerRotation(controllerType: crate::GlobalNamespace::OVRInput_Controller) -> crate::UnityEngine::Quaternion;
            static fn GetLocalControllerStatesWithoutPrediction(controllerType: crate::GlobalNamespace::OVRInput_Controller, position: __il::ByRefMut<crate::UnityEngine::Vector3>, rotation: __il::ByRefMut<crate::UnityEngine::Quaternion>, velocity: __il::ByRefMut<crate::UnityEngine::Vector3>, angularVelocity: __il::ByRefMut<crate::UnityEngine::Vector3>) -> bool;
            static fn GetLocalControllerVelocity(controllerType: crate::GlobalNamespace::OVRInput_Controller) -> crate::UnityEngine::Vector3;
            static fn GetOpenVRStringProperty(prop: crate::OVR::OpenVR::ETrackedDeviceProperty, deviceId: u32) -> __il::Gc<__il::Il2CppString>;
            static fn GetResolvedAxis1D(virtualMask: crate::GlobalNamespace::OVRInput_Axis1D, rawMask: crate::GlobalNamespace::OVRInput_RawAxis1D, controllerMask: crate::GlobalNamespace::OVRInput_Controller) -> f32;
            static fn GetResolvedAxis2D(virtualMask: crate::GlobalNamespace::OVRInput_Axis2D, rawMask: crate::GlobalNamespace::OVRInput_RawAxis2D, controllerMask: crate::GlobalNamespace::OVRInput_Controller) -> crate::UnityEngine::Vector2;
            static fn GetResolvedButton(virtualMask: crate::GlobalNamespace::OVRInput_Button, rawMask: crate::GlobalNamespace::OVRInput_RawButton, controllerMask: crate::GlobalNamespace::OVRInput_Controller) -> bool;
            static fn GetResolvedButtonDown(virtualMask: crate::GlobalNamespace::OVRInput_Button, rawMask: crate::GlobalNamespace::OVRInput_RawButton, controllerMask: crate::GlobalNamespace::OVRInput_Controller) -> bool;
            static fn GetResolvedButtonUp(virtualMask: crate::GlobalNamespace::OVRInput_Button, rawMask: crate::GlobalNamespace::OVRInput_RawButton, controllerMask: crate::GlobalNamespace::OVRInput_Controller) -> bool;
            static fn GetResolvedNearTouch(virtualMask: crate::GlobalNamespace::OVRInput_NearTouch, rawMask: crate::GlobalNamespace::OVRInput_RawNearTouch, controllerMask: crate::GlobalNamespace::OVRInput_Controller) -> bool;
            static fn GetResolvedNearTouchDown(virtualMask: crate::GlobalNamespace::OVRInput_NearTouch, rawMask: crate::GlobalNamespace::OVRInput_RawNearTouch, controllerMask: crate::GlobalNamespace::OVRInput_Controller) -> bool;
            static fn GetResolvedNearTouchUp(virtualMask: crate::GlobalNamespace::OVRInput_NearTouch, rawMask: crate::GlobalNamespace::OVRInput_RawNearTouch, controllerMask: crate::GlobalNamespace::OVRInput_Controller) -> bool;
            static fn GetResolvedTouch(virtualMask: crate::GlobalNamespace::OVRInput_Touch, rawMask: crate::GlobalNamespace::OVRInput_RawTouch, controllerMask: crate::GlobalNamespace::OVRInput_Controller) -> bool;
            static fn GetResolvedTouchDown(virtualMask: crate::GlobalNamespace::OVRInput_Touch, rawMask: crate::GlobalNamespace::OVRInput_RawTouch, controllerMask: crate::GlobalNamespace::OVRInput_Controller) -> bool;
            static fn GetResolvedTouchUp(virtualMask: crate::GlobalNamespace::OVRInput_Touch, rawMask: crate::GlobalNamespace::OVRInput_RawTouch, controllerMask: crate::GlobalNamespace::OVRInput_Controller) -> bool;
            static fn GetUp_OVRInput_Button0(virtualMask: crate::GlobalNamespace::OVRInput_Button, controllerMask: crate::GlobalNamespace::OVRInput_Controller) -> bool = "GetUp";
            static fn GetUp_OVRInput_NearTouch4(virtualMask: crate::GlobalNamespace::OVRInput_NearTouch, controllerMask: crate::GlobalNamespace::OVRInput_Controller) -> bool = "GetUp";
            static fn GetUp_OVRInput_RawButton1(rawMask: crate::GlobalNamespace::OVRInput_RawButton, controllerMask: crate::GlobalNamespace::OVRInput_Controller) -> bool = "GetUp";
            static fn GetUp_OVRInput_RawNearTouch5(rawMask: crate::GlobalNamespace::OVRInput_RawNearTouch, controllerMask: crate::GlobalNamespace::OVRInput_Controller) -> bool = "GetUp";
            static fn GetUp_OVRInput_RawTouch3(rawMask: crate::GlobalNamespace::OVRInput_RawTouch, controllerMask: crate::GlobalNamespace::OVRInput_Controller) -> bool = "GetUp";
            static fn GetUp_OVRInput_Touch2(virtualMask: crate::GlobalNamespace::OVRInput_Touch, controllerMask: crate::GlobalNamespace::OVRInput_Controller) -> bool = "GetUp";
            static fn Get_OVRInput_Axis1D6(virtualMask: crate::GlobalNamespace::OVRInput_Axis1D, controllerMask: crate::GlobalNamespace::OVRInput_Controller) -> f32 = "Get";
            static fn Get_OVRInput_Axis2D8(virtualMask: crate::GlobalNamespace::OVRInput_Axis2D, controllerMask: crate::GlobalNamespace::OVRInput_Controller) -> crate::UnityEngine::Vector2 = "Get";
            static fn Get_OVRInput_Button0(virtualMask: crate::GlobalNamespace::OVRInput_Button, controllerMask: crate::GlobalNamespace::OVRInput_Controller) -> bool = "Get";
            static fn Get_OVRInput_NearTouch4(virtualMask: crate::GlobalNamespace::OVRInput_NearTouch, controllerMask: crate::GlobalNamespace::OVRInput_Controller) -> bool = "Get";
            static fn Get_OVRInput_RawAxis1D7(rawMask: crate::GlobalNamespace::OVRInput_RawAxis1D, controllerMask: crate::GlobalNamespace::OVRInput_Controller) -> f32 = "Get";
            static fn Get_OVRInput_RawAxis2D9(rawMask: crate::GlobalNamespace::OVRInput_RawAxis2D, controllerMask: crate::GlobalNamespace::OVRInput_Controller) -> crate::UnityEngine::Vector2 = "Get";
            static fn Get_OVRInput_RawButton1(rawMask: crate::GlobalNamespace::OVRInput_RawButton, controllerMask: crate::GlobalNamespace::OVRInput_Controller) -> bool = "Get";
            static fn Get_OVRInput_RawNearTouch5(rawMask: crate::GlobalNamespace::OVRInput_RawNearTouch, controllerMask: crate::GlobalNamespace::OVRInput_Controller) -> bool = "Get";
            static fn Get_OVRInput_RawTouch3(rawMask: crate::GlobalNamespace::OVRInput_RawTouch, controllerMask: crate::GlobalNamespace::OVRInput_Controller) -> bool = "Get";
            static fn Get_OVRInput_Touch2(virtualMask: crate::GlobalNamespace::OVRInput_Touch, controllerMask: crate::GlobalNamespace::OVRInput_Controller) -> bool = "Get";
            static fn InitHapticInfo();
            static fn IsControllerConnected(controller: crate::GlobalNamespace::OVRInput_Controller) -> bool;
            static fn IsValidOpenVRDevice(deviceId: u32) -> bool;
            static fn PlayHapticImpulse(amplitude: f32, deviceNode: crate::UnityEngine::XR::XRNode);
            static fn SetControllerHapticsAmplitudeEnvelope(hapticsVibration: crate::GlobalNamespace::OVRInput_HapticsAmplitudeEnvelopeVibration, controllerMask: crate::GlobalNamespace::OVRInput_Controller);
            static fn SetControllerHapticsPcm(hapticsVibration: crate::GlobalNamespace::OVRInput_HapticsPcmVibration, controllerMask: crate::GlobalNamespace::OVRInput_Controller) -> i32;
            static fn SetControllerLocalizedVibration(hapticsLocationMask: crate::GlobalNamespace::OVRInput_HapticsLocation, frequency: f32, amplitude: f32, controllerMask: crate::GlobalNamespace::OVRInput_Controller);
            static fn SetControllerVibration(frequency: f32, amplitude: f32, controllerMask: crate::GlobalNamespace::OVRInput_Controller);
            static fn SetOpenVRLocalPose(leftPos: crate::UnityEngine::Vector3, rightPos: crate::UnityEngine::Vector3, leftRot: crate::UnityEngine::Quaternion, rightRot: crate::UnityEngine::Quaternion);
            static fn ShouldResolveController(controllerType: crate::GlobalNamespace::OVRInput_Controller, controllerMask: crate::GlobalNamespace::OVRInput_Controller) -> bool;
            static fn StartVibration(amplitude: f32, duration: f32, controllerNode: crate::UnityEngine::XR::XRNode);
            static fn Update();
            static fn UpdateXRControllerHaptics();
            static fn UpdateXRControllerNodeIds();
            static fn get_pluginSupportsActiveController() -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_OVRInput+Axis1D")]
cordl_type! {
    #[il2cpp("", "OVRInput/Axis1D")]
    enum OVRInput_Axis1D: i32 {
        Any = -1i32,
        None = 0i32,
        PrimaryHandTrigger = 4i32,
        PrimaryIndexTrigger = 1i32,
        PrimaryIndexTriggerCurl = 16i32,
        PrimaryIndexTriggerForce = 4096i32,
        PrimaryIndexTriggerSlide = 32i32,
        PrimaryStylusForce = 128i32,
        PrimaryThumbRestForce = 64i32,
        SecondaryHandTrigger = 8i32,
        SecondaryIndexTrigger = 2i32,
        SecondaryIndexTriggerCurl = 256i32,
        SecondaryIndexTriggerForce = 8192i32,
        SecondaryIndexTriggerSlide = 512i32,
        SecondaryStylusForce = 2048i32,
        SecondaryThumbRestForce = 1024i32,
    }
}
#[cfg(feature = "cordl_class_OVRInput+Axis2D")]
cordl_type! {
    #[il2cpp("", "OVRInput/Axis2D")]
    enum OVRInput_Axis2D: i32 {
        Any = -1i32,
        None = 0i32,
        PrimaryThumbstick = 1i32,
        PrimaryTouchpad = 4i32,
        SecondaryThumbstick = 2i32,
        SecondaryTouchpad = 8i32,
    }
}
#[cfg(feature = "cordl_class_OVRInput+Button")]
cordl_type! {
    #[il2cpp("", "OVRInput/Button")]
    enum OVRInput_Button: i32 {
        Any = -1i32,
        Back = 512i32,
        Down = 536870912i32,
        DpadDown = 32i32,
        DpadLeft = 64i32,
        DpadRight = 128i32,
        DpadUp = 16i32,
        Four = 8i32,
        Left = 1073741824i32,
        None = 0i32,
        One = 1i32,
        PrimaryHandTrigger = 16384i32,
        PrimaryIndexTrigger = 8192i32,
        PrimaryShoulder = 4096i32,
        PrimaryThumbstick = 32768i32,
        PrimaryThumbstickDown = 131072i32,
        PrimaryThumbstickLeft = 262144i32,
        PrimaryThumbstickRight = 524288i32,
        PrimaryThumbstickUp = 65536i32,
        PrimaryTouchpad = 1024i32,
        Right = -2147483648i32,
        SecondaryHandTrigger = 4194304i32,
        SecondaryIndexTrigger = 2097152i32,
        SecondaryShoulder = 1048576i32,
        SecondaryThumbstick = 8388608i32,
        SecondaryThumbstickDown = 33554432i32,
        SecondaryThumbstickLeft = 67108864i32,
        SecondaryThumbstickRight = 134217728i32,
        SecondaryThumbstickUp = 16777216i32,
        SecondaryTouchpad = 2048i32,
        Start = 256i32,
        Three = 4i32,
        Two = 2i32,
        Up = 268435456i32,
    }
}
#[cfg(feature = "cordl_class_OVRInput+Controller")]
cordl_type! {
    #[il2cpp("", "OVRInput/Controller")]
    enum OVRInput_Controller: i32 {
        Active = -2147483648i32,
        All = -1i32,
        Gamepad = 16i32,
        Hands = 96i32,
        LHand = 32i32,
        LTouch = 1i32,
        None = 0i32,
        RHand = 64i32,
        RTouch = 2i32,
        Remote = 4i32,
        Touch = 3i32,
    }
}
#[cfg(feature = "cordl_class_OVRInput+ControllerInHandState")]
cordl_type! {
    #[il2cpp("", "OVRInput/ControllerInHandState")]
    enum OVRInput_ControllerInHandState: i32 {
        ControllerInHand = 1i32,
        ControllerNotInHand = 2i32,
        NoHand = 0i32,
    }
}
#[cfg(feature = "cordl_class_OVRInput+Hand")]
cordl_type! {
    #[il2cpp("", "OVRInput/Hand")]
    enum OVRInput_Hand: i32 {
        HandLeft = 0i32,
        HandRight = 1i32,
        None = -1i32,
    }
}
#[cfg(feature = "cordl_class_OVRInput+Handedness")]
cordl_type! {
    #[il2cpp("", "OVRInput/Handedness")]
    enum OVRInput_Handedness: i32 {
        LeftHanded = 1i32,
        RightHanded = 2i32,
        Unsupported = 0i32,
    }
}
#[cfg(feature = "cordl_class_OVRInput+HapticInfo")]
cordl_type! {
    #[il2cpp("", "OVRInput/HapticInfo", feature = "OVRInput+HapticInfo")]
    class OVRInput_HapticInfo: __il::Il2CppObject {
        fields {
            pub playingHaptics: bool,
            pub hapticsDurationPlayed: f32,
            pub hapticsDuration: f32,
            pub hapticAmplitude: f32,
            pub node: crate::UnityEngine::XR::XRNode,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVRInput+HapticsAmplitudeEnvelopeVibration")]
cordl_type! {
    #[il2cpp("", "OVRInput/HapticsAmplitudeEnvelopeVibration", feature = "OVRInput+HapticsAmplitudeEnvelopeVibration")]
    struct OVRInput_HapticsAmplitudeEnvelopeVibration {
        fields {
            pub SamplesCount: i32,
            pub Samples: __il::Gc<__il::Il2CppArray<f32>>,
            pub Duration: f32,
        }
    }
}
#[cfg(feature = "cordl_class_OVRInput+HapticsLocation")]
cordl_type! {
    #[il2cpp("", "OVRInput/HapticsLocation")]
    enum OVRInput_HapticsLocation: i32 {
        Hand = 1i32,
        Index = 4i32,
        None = 0i32,
        Thumb = 2i32,
    }
}
#[cfg(feature = "cordl_class_OVRInput+HapticsPcmVibration")]
cordl_type! {
    #[il2cpp("", "OVRInput/HapticsPcmVibration", feature = "OVRInput+HapticsPcmVibration")]
    struct OVRInput_HapticsPcmVibration {
        fields {
            pub SamplesCount: i32,
            pub Samples: __il::Gc<__il::Il2CppArray<f32>>,
            pub SampleRateHz: f32,
            pub Append: bool,
        }
    }
}
#[cfg(feature = "cordl_class_OVRInput+InputDeviceShowState")]
cordl_type! {
    #[il2cpp("", "OVRInput/InputDeviceShowState")]
    enum OVRInput_InputDeviceShowState: i32 {
        Always = 0i32,
        ControllerInHand = 2i32,
        ControllerInHandOrNoHand = 1i32,
        ControllerNotInHand = 3i32,
        NoHand = 4i32,
    }
}
#[cfg(feature = "cordl_class_OVRInput+InteractionProfile")]
cordl_type! {
    #[il2cpp("", "OVRInput/InteractionProfile")]
    enum OVRInput_InteractionProfile: i32 {
        None = 0i32,
        Touch = 1i32,
        TouchPlus = 4i32,
        TouchPro = 2i32,
    }
}
#[cfg(feature = "cordl_class_OVRInput+NearTouch")]
cordl_type! {
    #[il2cpp("", "OVRInput/NearTouch")]
    enum OVRInput_NearTouch: i32 {
        Any = -1i32,
        None = 0i32,
        PrimaryIndexTrigger = 1i32,
        PrimaryThumbButtons = 2i32,
        SecondaryIndexTrigger = 4i32,
        SecondaryThumbButtons = 8i32,
    }
}
#[cfg(feature = "cordl_class_OVRInput+OVRControllerBase")]
cordl_type! {
    #[il2cpp("", "OVRInput/OVRControllerBase", feature = "OVRInput+OVRControllerBase")]
    class OVRInput_OVRControllerBase: __il::Il2CppObject, contract = OVRInput_OVRControllerBase_Methods {
        fields {
            pub controllerType: crate::GlobalNamespace::OVRInput_Controller,
            pub buttonMap: __il::Gc<crate::GlobalNamespace::OVRInput_OVRControllerBase_VirtualButtonMap>,
            pub touchMap: __il::Gc<crate::GlobalNamespace::OVRInput_OVRControllerBase_VirtualTouchMap>,
            pub nearTouchMap: __il::Gc<crate::GlobalNamespace::OVRInput_OVRControllerBase_VirtualNearTouchMap>,
            pub axis1DMap: __il::Gc<crate::GlobalNamespace::OVRInput_OVRControllerBase_VirtualAxis1DMap>,
            pub axis2DMap: __il::Gc<crate::GlobalNamespace::OVRInput_OVRControllerBase_VirtualAxis2DMap>,
            pub previousState: crate::GlobalNamespace::OVRPlugin_ControllerState6,
            pub currentState: crate::GlobalNamespace::OVRPlugin_ControllerState6,
            pub shouldApplyDeadzone: bool,
            pub HapticsPcmSamplesConsumedCache: __il::Gc<__il::Il2CppArray<u32>>,
        }
        types {
            #[cfg(feature = "OVRInput+OVRControllerBase+VirtualAxis1DMap")]
            pub VirtualAxis1DMap = crate::GlobalNamespace::OVRInput_OVRControllerBase_VirtualAxis1DMap;
            #[cfg(feature = "OVRInput+OVRControllerBase+VirtualAxis2DMap")]
            pub VirtualAxis2DMap = crate::GlobalNamespace::OVRInput_OVRControllerBase_VirtualAxis2DMap;
            #[cfg(feature = "OVRInput+OVRControllerBase+VirtualButtonMap")]
            pub VirtualButtonMap = crate::GlobalNamespace::OVRInput_OVRControllerBase_VirtualButtonMap;
            #[cfg(feature = "OVRInput+OVRControllerBase+VirtualNearTouchMap")]
            pub VirtualNearTouchMap = crate::GlobalNamespace::OVRInput_OVRControllerBase_VirtualNearTouchMap;
            #[cfg(feature = "OVRInput+OVRControllerBase+VirtualTouchMap")]
            pub VirtualTouchMap = crate::GlobalNamespace::OVRInput_OVRControllerBase_VirtualTouchMap;
        }
        methods {
            abstract(14) fn ConfigureAxis1DMap();
            abstract(15) fn ConfigureAxis2DMap();
            abstract(11) fn ConfigureButtonMap();
            abstract(13) fn ConfigureNearTouchMap();
            abstract(12) fn ConfigureTouchMap();
            virtual(10) fn GetBatteryPercentRemaining() -> u8;
            virtual(9) fn GetControllerSampleRateHz() -> f32;
            inst fn GetOpenVRControllerState(controllerType: crate::GlobalNamespace::OVRInput_Controller) -> crate::GlobalNamespace::OVRPlugin_ControllerState6;
            ctor fn New();
            inst fn ResolveToRawMask_OVRInput_Axis1D3(virtualMask: crate::GlobalNamespace::OVRInput_Axis1D) -> crate::GlobalNamespace::OVRInput_RawAxis1D = "ResolveToRawMask";
            inst fn ResolveToRawMask_OVRInput_Axis2D4(virtualMask: crate::GlobalNamespace::OVRInput_Axis2D) -> crate::GlobalNamespace::OVRInput_RawAxis2D = "ResolveToRawMask";
            inst fn ResolveToRawMask_OVRInput_Button0(virtualMask: crate::GlobalNamespace::OVRInput_Button) -> crate::GlobalNamespace::OVRInput_RawButton = "ResolveToRawMask";
            inst fn ResolveToRawMask_OVRInput_NearTouch2(virtualMask: crate::GlobalNamespace::OVRInput_NearTouch) -> crate::GlobalNamespace::OVRInput_RawNearTouch = "ResolveToRawMask";
            inst fn ResolveToRawMask_OVRInput_Touch1(virtualMask: crate::GlobalNamespace::OVRInput_Touch) -> crate::GlobalNamespace::OVRInput_RawTouch = "ResolveToRawMask";
            virtual(7) fn SetControllerHapticsAmplitudeEnvelope(hapticsVibration: crate::GlobalNamespace::OVRInput_HapticsAmplitudeEnvelopeVibration);
            virtual(8) fn SetControllerHapticsPcm(hapticsVibration: crate::GlobalNamespace::OVRInput_HapticsPcmVibration) -> i32;
            virtual(6) fn SetControllerLocalizedVibration(hapticsLocationMask: crate::GlobalNamespace::OVRInput_HapticsLocation, frequency: f32, amplitude: f32);
            virtual(5) fn SetControllerVibration(frequency: f32, amplitude: f32);
            virtual(4) fn Update() -> crate::GlobalNamespace::OVRInput_Controller;
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVRInput+OVRControllerBase+VirtualAxis1DMap")]
cordl_type! {
    #[il2cpp("", "OVRInput/OVRControllerBase/VirtualAxis1DMap", feature = "OVRInput+OVRControllerBase+VirtualAxis1DMap")]
    class OVRInput_OVRControllerBase_VirtualAxis1DMap: __il::Il2CppObject {
        fields {
            pub None: crate::GlobalNamespace::OVRInput_RawAxis1D,
            pub PrimaryIndexTrigger: crate::GlobalNamespace::OVRInput_RawAxis1D,
            pub PrimaryHandTrigger: crate::GlobalNamespace::OVRInput_RawAxis1D,
            pub SecondaryIndexTrigger: crate::GlobalNamespace::OVRInput_RawAxis1D,
            pub SecondaryHandTrigger: crate::GlobalNamespace::OVRInput_RawAxis1D,
            pub PrimaryIndexTriggerCurl: crate::GlobalNamespace::OVRInput_RawAxis1D,
            pub PrimaryIndexTriggerSlide: crate::GlobalNamespace::OVRInput_RawAxis1D,
            pub PrimaryThumbRestForce: crate::GlobalNamespace::OVRInput_RawAxis1D,
            pub PrimaryStylusForce: crate::GlobalNamespace::OVRInput_RawAxis1D,
            pub SecondaryIndexTriggerCurl: crate::GlobalNamespace::OVRInput_RawAxis1D,
            pub SecondaryIndexTriggerSlide: crate::GlobalNamespace::OVRInput_RawAxis1D,
            pub SecondaryThumbRestForce: crate::GlobalNamespace::OVRInput_RawAxis1D,
            pub SecondaryStylusForce: crate::GlobalNamespace::OVRInput_RawAxis1D,
            pub PrimaryIndexTriggerForce: crate::GlobalNamespace::OVRInput_RawAxis1D,
            pub SecondaryIndexTriggerForce: crate::GlobalNamespace::OVRInput_RawAxis1D,
        }
        methods {
            ctor fn New();
            inst fn ToRawMask(virtualMask: crate::GlobalNamespace::OVRInput_Axis1D) -> crate::GlobalNamespace::OVRInput_RawAxis1D;
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVRInput+OVRControllerBase+VirtualAxis2DMap")]
cordl_type! {
    #[il2cpp("", "OVRInput/OVRControllerBase/VirtualAxis2DMap", feature = "OVRInput+OVRControllerBase+VirtualAxis2DMap")]
    class OVRInput_OVRControllerBase_VirtualAxis2DMap: __il::Il2CppObject {
        fields {
            pub None: crate::GlobalNamespace::OVRInput_RawAxis2D,
            pub PrimaryThumbstick: crate::GlobalNamespace::OVRInput_RawAxis2D,
            pub PrimaryTouchpad: crate::GlobalNamespace::OVRInput_RawAxis2D,
            pub SecondaryThumbstick: crate::GlobalNamespace::OVRInput_RawAxis2D,
            pub SecondaryTouchpad: crate::GlobalNamespace::OVRInput_RawAxis2D,
        }
        methods {
            ctor fn New();
            inst fn ToRawMask(virtualMask: crate::GlobalNamespace::OVRInput_Axis2D) -> crate::GlobalNamespace::OVRInput_RawAxis2D;
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVRInput+OVRControllerBase+VirtualButtonMap")]
cordl_type! {
    #[il2cpp("", "OVRInput/OVRControllerBase/VirtualButtonMap", feature = "OVRInput+OVRControllerBase+VirtualButtonMap")]
    class OVRInput_OVRControllerBase_VirtualButtonMap: __il::Il2CppObject {
        fields {
            pub None: crate::GlobalNamespace::OVRInput_RawButton,
            pub One: crate::GlobalNamespace::OVRInput_RawButton,
            pub Two: crate::GlobalNamespace::OVRInput_RawButton,
            pub Three: crate::GlobalNamespace::OVRInput_RawButton,
            pub Four: crate::GlobalNamespace::OVRInput_RawButton,
            pub Start: crate::GlobalNamespace::OVRInput_RawButton,
            pub Back: crate::GlobalNamespace::OVRInput_RawButton,
            pub PrimaryShoulder: crate::GlobalNamespace::OVRInput_RawButton,
            pub PrimaryIndexTrigger: crate::GlobalNamespace::OVRInput_RawButton,
            pub PrimaryHandTrigger: crate::GlobalNamespace::OVRInput_RawButton,
            pub PrimaryThumbstick: crate::GlobalNamespace::OVRInput_RawButton,
            pub PrimaryThumbstickUp: crate::GlobalNamespace::OVRInput_RawButton,
            pub PrimaryThumbstickDown: crate::GlobalNamespace::OVRInput_RawButton,
            pub PrimaryThumbstickLeft: crate::GlobalNamespace::OVRInput_RawButton,
            pub PrimaryThumbstickRight: crate::GlobalNamespace::OVRInput_RawButton,
            pub PrimaryTouchpad: crate::GlobalNamespace::OVRInput_RawButton,
            pub SecondaryShoulder: crate::GlobalNamespace::OVRInput_RawButton,
            pub SecondaryIndexTrigger: crate::GlobalNamespace::OVRInput_RawButton,
            pub SecondaryHandTrigger: crate::GlobalNamespace::OVRInput_RawButton,
            pub SecondaryThumbstick: crate::GlobalNamespace::OVRInput_RawButton,
            pub SecondaryThumbstickUp: crate::GlobalNamespace::OVRInput_RawButton,
            pub SecondaryThumbstickDown: crate::GlobalNamespace::OVRInput_RawButton,
            pub SecondaryThumbstickLeft: crate::GlobalNamespace::OVRInput_RawButton,
            pub SecondaryThumbstickRight: crate::GlobalNamespace::OVRInput_RawButton,
            pub SecondaryTouchpad: crate::GlobalNamespace::OVRInput_RawButton,
            pub DpadUp: crate::GlobalNamespace::OVRInput_RawButton,
            pub DpadDown: crate::GlobalNamespace::OVRInput_RawButton,
            pub DpadLeft: crate::GlobalNamespace::OVRInput_RawButton,
            pub DpadRight: crate::GlobalNamespace::OVRInput_RawButton,
            pub Up: crate::GlobalNamespace::OVRInput_RawButton,
            pub Down: crate::GlobalNamespace::OVRInput_RawButton,
            pub Left: crate::GlobalNamespace::OVRInput_RawButton,
            pub Right: crate::GlobalNamespace::OVRInput_RawButton,
        }
        methods {
            ctor fn New();
            inst fn ToRawMask(virtualMask: crate::GlobalNamespace::OVRInput_Button) -> crate::GlobalNamespace::OVRInput_RawButton;
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVRInput+OVRControllerBase+VirtualNearTouchMap")]
cordl_type! {
    #[il2cpp("", "OVRInput/OVRControllerBase/VirtualNearTouchMap", feature = "OVRInput+OVRControllerBase+VirtualNearTouchMap")]
    class OVRInput_OVRControllerBase_VirtualNearTouchMap: __il::Il2CppObject {
        fields {
            pub None: crate::GlobalNamespace::OVRInput_RawNearTouch,
            pub PrimaryIndexTrigger: crate::GlobalNamespace::OVRInput_RawNearTouch,
            pub PrimaryThumbButtons: crate::GlobalNamespace::OVRInput_RawNearTouch,
            pub SecondaryIndexTrigger: crate::GlobalNamespace::OVRInput_RawNearTouch,
            pub SecondaryThumbButtons: crate::GlobalNamespace::OVRInput_RawNearTouch,
        }
        methods {
            ctor fn New();
            inst fn ToRawMask(virtualMask: crate::GlobalNamespace::OVRInput_NearTouch) -> crate::GlobalNamespace::OVRInput_RawNearTouch;
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVRInput+OVRControllerBase+VirtualTouchMap")]
cordl_type! {
    #[il2cpp("", "OVRInput/OVRControllerBase/VirtualTouchMap", feature = "OVRInput+OVRControllerBase+VirtualTouchMap")]
    class OVRInput_OVRControllerBase_VirtualTouchMap: __il::Il2CppObject {
        fields {
            pub None: crate::GlobalNamespace::OVRInput_RawTouch,
            pub One: crate::GlobalNamespace::OVRInput_RawTouch,
            pub Two: crate::GlobalNamespace::OVRInput_RawTouch,
            pub Three: crate::GlobalNamespace::OVRInput_RawTouch,
            pub Four: crate::GlobalNamespace::OVRInput_RawTouch,
            pub PrimaryIndexTrigger: crate::GlobalNamespace::OVRInput_RawTouch,
            pub PrimaryThumbstick: crate::GlobalNamespace::OVRInput_RawTouch,
            pub PrimaryThumbRest: crate::GlobalNamespace::OVRInput_RawTouch,
            pub PrimaryTouchpad: crate::GlobalNamespace::OVRInput_RawTouch,
            pub SecondaryIndexTrigger: crate::GlobalNamespace::OVRInput_RawTouch,
            pub SecondaryThumbstick: crate::GlobalNamespace::OVRInput_RawTouch,
            pub SecondaryThumbRest: crate::GlobalNamespace::OVRInput_RawTouch,
            pub SecondaryTouchpad: crate::GlobalNamespace::OVRInput_RawTouch,
        }
        methods {
            ctor fn New();
            inst fn ToRawMask(virtualMask: crate::GlobalNamespace::OVRInput_Touch) -> crate::GlobalNamespace::OVRInput_RawTouch;
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVRInput+OVRControllerGamepadAndroid")]
cordl_type! {
    #[il2cpp("", "OVRInput/OVRControllerGamepadAndroid", feature = "OVRInput+OVRControllerGamepadAndroid")]
    class OVRInput_OVRControllerGamepadAndroid: crate::GlobalNamespace::OVRInput_OVRControllerBase {
        methods {
            virtual(14) fn ConfigureAxis1DMap();
            virtual(15) fn ConfigureAxis2DMap();
            virtual(11) fn ConfigureButtonMap();
            virtual(13) fn ConfigureNearTouchMap();
            virtual(12) fn ConfigureTouchMap();
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVRInput+OVRControllerGamepadPC")]
cordl_type! {
    #[il2cpp("", "OVRInput/OVRControllerGamepadPC", feature = "OVRInput+OVRControllerGamepadPC")]
    class OVRInput_OVRControllerGamepadPC: crate::GlobalNamespace::OVRInput_OVRControllerBase {
        methods {
            virtual(14) fn ConfigureAxis1DMap();
            virtual(15) fn ConfigureAxis2DMap();
            virtual(11) fn ConfigureButtonMap();
            virtual(13) fn ConfigureNearTouchMap();
            virtual(12) fn ConfigureTouchMap();
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVRInput+OVRControllerHands")]
cordl_type! {
    #[il2cpp("", "OVRInput/OVRControllerHands", feature = "OVRInput+OVRControllerHands")]
    class OVRInput_OVRControllerHands: crate::GlobalNamespace::OVRInput_OVRControllerBase {
        methods {
            virtual(14) fn ConfigureAxis1DMap();
            virtual(15) fn ConfigureAxis2DMap();
            virtual(11) fn ConfigureButtonMap();
            virtual(13) fn ConfigureNearTouchMap();
            virtual(12) fn ConfigureTouchMap();
            virtual(10) fn GetBatteryPercentRemaining() -> u8;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVRInput+OVRControllerLHand")]
cordl_type! {
    #[il2cpp("", "OVRInput/OVRControllerLHand", feature = "OVRInput+OVRControllerLHand")]
    class OVRInput_OVRControllerLHand: crate::GlobalNamespace::OVRInput_OVRControllerBase {
        methods {
            virtual(14) fn ConfigureAxis1DMap();
            virtual(15) fn ConfigureAxis2DMap();
            virtual(11) fn ConfigureButtonMap();
            virtual(13) fn ConfigureNearTouchMap();
            virtual(12) fn ConfigureTouchMap();
            virtual(10) fn GetBatteryPercentRemaining() -> u8;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVRInput+OVRControllerLTouch")]
cordl_type! {
    #[il2cpp("", "OVRInput/OVRControllerLTouch", feature = "OVRInput+OVRControllerLTouch")]
    class OVRInput_OVRControllerLTouch: crate::GlobalNamespace::OVRInput_OVRControllerBase {
        methods {
            virtual(14) fn ConfigureAxis1DMap();
            virtual(15) fn ConfigureAxis2DMap();
            virtual(11) fn ConfigureButtonMap();
            virtual(13) fn ConfigureNearTouchMap();
            virtual(12) fn ConfigureTouchMap();
            virtual(10) fn GetBatteryPercentRemaining() -> u8;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVRInput+OVRControllerRHand")]
cordl_type! {
    #[il2cpp("", "OVRInput/OVRControllerRHand", feature = "OVRInput+OVRControllerRHand")]
    class OVRInput_OVRControllerRHand: crate::GlobalNamespace::OVRInput_OVRControllerBase {
        methods {
            virtual(14) fn ConfigureAxis1DMap();
            virtual(15) fn ConfigureAxis2DMap();
            virtual(11) fn ConfigureButtonMap();
            virtual(13) fn ConfigureNearTouchMap();
            virtual(12) fn ConfigureTouchMap();
            virtual(10) fn GetBatteryPercentRemaining() -> u8;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVRInput+OVRControllerRTouch")]
cordl_type! {
    #[il2cpp("", "OVRInput/OVRControllerRTouch", feature = "OVRInput+OVRControllerRTouch")]
    class OVRInput_OVRControllerRTouch: crate::GlobalNamespace::OVRInput_OVRControllerBase {
        methods {
            virtual(14) fn ConfigureAxis1DMap();
            virtual(15) fn ConfigureAxis2DMap();
            virtual(11) fn ConfigureButtonMap();
            virtual(13) fn ConfigureNearTouchMap();
            virtual(12) fn ConfigureTouchMap();
            virtual(10) fn GetBatteryPercentRemaining() -> u8;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVRInput+OVRControllerRemote")]
cordl_type! {
    #[il2cpp("", "OVRInput/OVRControllerRemote", feature = "OVRInput+OVRControllerRemote")]
    class OVRInput_OVRControllerRemote: crate::GlobalNamespace::OVRInput_OVRControllerBase {
        methods {
            virtual(14) fn ConfigureAxis1DMap();
            virtual(15) fn ConfigureAxis2DMap();
            virtual(11) fn ConfigureButtonMap();
            virtual(13) fn ConfigureNearTouchMap();
            virtual(12) fn ConfigureTouchMap();
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVRInput+OVRControllerTouch")]
cordl_type! {
    #[il2cpp("", "OVRInput/OVRControllerTouch", feature = "OVRInput+OVRControllerTouch")]
    class OVRInput_OVRControllerTouch: crate::GlobalNamespace::OVRInput_OVRControllerBase {
        methods {
            virtual(14) fn ConfigureAxis1DMap();
            virtual(15) fn ConfigureAxis2DMap();
            virtual(11) fn ConfigureButtonMap();
            virtual(13) fn ConfigureNearTouchMap();
            virtual(12) fn ConfigureTouchMap();
            virtual(10) fn GetBatteryPercentRemaining() -> u8;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVRInput+OpenVRButton")]
cordl_type! {
    #[il2cpp("", "OVRInput/OpenVRButton")]
    enum OVRInput_OpenVRButton: u64 {
        Grip = 4u64,
        None = 0u64,
        Thumbstick = 4294967296u64,
        Two = 2u64,
    }
}
#[cfg(feature = "cordl_class_OVRInput+OpenVRController")]
cordl_type! {
    #[il2cpp("", "OVRInput/OpenVRController")]
    enum OVRInput_OpenVRController: u64 {
        OculusTouch = 1u64,
        Unknown = 0u64,
        ViveController = 2u64,
        WindowsMRController = 3u64,
    }
}
#[cfg(feature = "cordl_class_OVRInput+OpenVRControllerDetails")]
cordl_type! {
    #[il2cpp("", "OVRInput/OpenVRControllerDetails", feature = "OVRInput+OpenVRControllerDetails")]
    struct OVRInput_OpenVRControllerDetails {
        fields {
            pub state: crate::OVR::OpenVR::VRControllerState_t,
            pub controllerType: crate::GlobalNamespace::OVRInput_OpenVRController,
            pub deviceID: u32,
            pub localPosition: crate::UnityEngine::Vector3,
            pub localOrientation: crate::UnityEngine::Quaternion,
        }
    }
}
#[cfg(feature = "cordl_class_OVRInput+RawAxis1D")]
cordl_type! {
    #[il2cpp("", "OVRInput/RawAxis1D")]
    enum OVRInput_RawAxis1D: i32 {
        Any = -1i32,
        LHandTrigger = 4i32,
        LIndexTrigger = 1i32,
        LIndexTriggerCurl = 16i32,
        LIndexTriggerForce = 4096i32,
        LIndexTriggerSlide = 32i32,
        LStylusForce = 128i32,
        LThumbRestForce = 64i32,
        None = 0i32,
        RHandTrigger = 8i32,
        RIndexTrigger = 2i32,
        RIndexTriggerCurl = 256i32,
        RIndexTriggerForce = 8192i32,
        RIndexTriggerSlide = 512i32,
        RStylusForce = 2048i32,
        RThumbRestForce = 1024i32,
    }
}
#[cfg(feature = "cordl_class_OVRInput+RawAxis2D")]
cordl_type! {
    #[il2cpp("", "OVRInput/RawAxis2D")]
    enum OVRInput_RawAxis2D: i32 {
        Any = -1i32,
        LThumbstick = 1i32,
        LTouchpad = 4i32,
        None = 0i32,
        RThumbstick = 2i32,
        RTouchpad = 8i32,
    }
}
#[cfg(feature = "cordl_class_OVRInput+RawButton")]
cordl_type! {
    #[il2cpp("", "OVRInput/RawButton")]
    enum OVRInput_RawButton: i32 {
        A = 1i32,
        Any = -1i32,
        B = 2i32,
        Back = 2097152i32,
        DpadDown = 131072i32,
        DpadLeft = 262144i32,
        DpadRight = 524288i32,
        DpadUp = 65536i32,
        LHandTrigger = 536870912i32,
        LIndexTrigger = 268435456i32,
        LShoulder = 2048i32,
        LThumbstick = 1024i32,
        LThumbstickDown = 32i32,
        LThumbstickLeft = 64i32,
        LThumbstickRight = 128i32,
        LThumbstickUp = 16i32,
        LTouchpad = 1073741824i32,
        None = 0i32,
        RHandTrigger = 134217728i32,
        RIndexTrigger = 67108864i32,
        RShoulder = 8i32,
        RThumbstick = 4i32,
        RThumbstickDown = 8192i32,
        RThumbstickLeft = 16384i32,
        RThumbstickRight = 32768i32,
        RThumbstickUp = 4096i32,
        RTouchpad = -2147483648i32,
        Start = 1048576i32,
        X = 256i32,
        Y = 512i32,
    }
}
#[cfg(feature = "cordl_class_OVRInput+RawNearTouch")]
cordl_type! {
    #[il2cpp("", "OVRInput/RawNearTouch")]
    enum OVRInput_RawNearTouch: i32 {
        Any = -1i32,
        LIndexTrigger = 1i32,
        LThumbButtons = 2i32,
        None = 0i32,
        RIndexTrigger = 4i32,
        RThumbButtons = 8i32,
    }
}
#[cfg(feature = "cordl_class_OVRInput+RawTouch")]
cordl_type! {
    #[il2cpp("", "OVRInput/RawTouch")]
    enum OVRInput_RawTouch: i32 {
        A = 1i32,
        Any = -1i32,
        B = 2i32,
        LIndexTrigger = 4096i32,
        LThumbRest = 2048i32,
        LThumbstick = 1024i32,
        LTouchpad = 1073741824i32,
        None = 0i32,
        RIndexTrigger = 16i32,
        RThumbRest = 8i32,
        RThumbstick = 4i32,
        RTouchpad = -2147483648i32,
        X = 256i32,
        Y = 512i32,
    }
}
#[cfg(feature = "cordl_class_OVRInput+Touch")]
cordl_type! {
    #[il2cpp("", "OVRInput/Touch")]
    enum OVRInput_Touch: i32 {
        Any = -1i32,
        Four = 8i32,
        None = 0i32,
        One = 1i32,
        PrimaryIndexTrigger = 8192i32,
        PrimaryThumbRest = 4096i32,
        PrimaryThumbstick = 32768i32,
        PrimaryTouchpad = 1024i32,
        SecondaryIndexTrigger = 2097152i32,
        SecondaryThumbRest = 1048576i32,
        SecondaryThumbstick = 8388608i32,
        SecondaryTouchpad = 2048i32,
        Three = 4i32,
        Two = 2i32,
    }
}
