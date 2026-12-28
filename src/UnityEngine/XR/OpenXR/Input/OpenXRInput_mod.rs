use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+XR+OpenXR+Input+OpenXRInput")]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR.Input", "OpenXRInput", feature = "UnityEngine+XR+OpenXR+Input+OpenXRInput")]
    class OpenXRInput: __il::Il2CppObject {
        consts {
            Library: &'static str = "UnityOpenXR";
            s_devicePoseActionName: &'static str = "devicepose";
            s_pointerActionName: &'static str = "pointer";
        }
        types {
            #[cfg(feature = "UnityEngine+XR+OpenXR+Input+OpenXRInput+GetInternalDeviceIdCommand")]
            pub GetInternalDeviceIdCommand = crate::UnityEngine::XR::OpenXR::Input::OpenXRInput_GetInternalDeviceIdCommand;
            #[cfg(feature = "UnityEngine+XR+OpenXR+Input+OpenXRInput+InputSourceNameFlags")]
            pub InputSourceNameFlags = crate::UnityEngine::XR::OpenXR::Input::OpenXRInput_InputSourceNameFlags;
            #[cfg(feature = "UnityEngine+XR+OpenXR+Input+OpenXRInput+SerializedBinding")]
            pub SerializedBinding = crate::UnityEngine::XR::OpenXR::Input::OpenXRInput_SerializedBinding;
            #[cfg(feature = "UnityEngine+XR+OpenXR+Input+OpenXRInput+SerializedGuid")]
            pub SerializedGuid = crate::UnityEngine::XR::OpenXR::Input::OpenXRInput_SerializedGuid;
        }
        methods {
            static fn AttachActionSets();
            static fn CreateActions(actionMaps: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::XR::OpenXR::Features::OpenXRInteractionFeature_ActionMapConfig>>>, interactionProfiles: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::XR::OpenXR::Input::OpenXRInput_SerializedBinding>>>>) -> bool;
            static fn GetActionHandleName(control: __il::Gc<crate::UnityEngine::InputSystem::InputControl>) -> __il::Gc<__il::Il2CppString>;
            static fn GetActionHandle_InputAction_InputDevice2(inputAction: __il::Gc<crate::UnityEngine::InputSystem::InputAction>, inputDevice: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>) -> u64 = "GetActionHandle";
            static fn GetActionHandle_InputDevice_Il2CppString1(device: crate::UnityEngine::XR::InputDevice, usageName: __il::Gc<__il::Il2CppString>) -> u64 = "GetActionHandle";
            static fn GetActionHandle_InputDevice_InputFeatureUsage0(device: crate::UnityEngine::XR::InputDevice, usage: crate::UnityEngine::XR::InputFeatureUsage) -> u64 = "GetActionHandle";
            static fn GetActionIsActive_InputAction0(inputAction: __il::Gc<crate::UnityEngine::InputSystem::InputAction>) -> bool = "GetActionIsActive";
            static fn GetActionIsActive_InputDevice_Il2CppString2(device: crate::UnityEngine::XR::InputDevice, usageName: __il::Gc<__il::Il2CppString>) -> bool = "GetActionIsActive";
            static fn GetActionIsActive_InputDevice_InputFeatureUsage1(device: crate::UnityEngine::XR::InputDevice, usage: crate::UnityEngine::XR::InputFeatureUsage) -> bool = "GetActionIsActive";
            static fn GetDeviceId_InputDevice0(inputDevice: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>) -> u32 = "GetDeviceId";
            static fn GetDeviceId_InputDevice1(inputDevice: crate::UnityEngine::XR::InputDevice) -> u32 = "GetDeviceId";
            static fn Internal_AttachActionSets() -> bool;
            static fn Internal_CreateAction(actionSetId: u64, name: __il::Gc<__il::Il2CppString>, localizedName: __il::Gc<__il::Il2CppString>, actionType: u32, guid: crate::UnityEngine::XR::OpenXR::Input::OpenXRInput_SerializedGuid, userPaths: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, userPathCount: u32, isAdditive: bool, usages: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, usageCount: u32) -> u64;
            static fn Internal_CreateActionSet(name: __il::Gc<__il::Il2CppString>, localizedName: __il::Gc<__il::Il2CppString>, guid: crate::UnityEngine::XR::OpenXR::Input::OpenXRInput_SerializedGuid) -> u64;
            static fn Internal_GetActionId(deviceId: u32, name: __il::Gc<__il::Il2CppString>) -> u64;
            static fn Internal_GetActionIdNoISX(deviceId: u32, usageName: __il::Gc<__il::Il2CppString>) -> u64;
            static fn Internal_GetActionIsActive(deviceId: u32, name: __il::Gc<__il::Il2CppString>) -> bool;
            static fn Internal_GetActionIsActiveNoISX(deviceId: u32, name: __il::Gc<__il::Il2CppString>) -> bool;
            static fn Internal_GetDeviceId(characteristics: crate::UnityEngine::XR::InputDeviceCharacteristics, name: __il::Gc<__il::Il2CppString>) -> u32;
            static fn Internal_RegisterDeviceDefinition(userPath: __il::Gc<__il::Il2CppString>, interactionProfile: __il::Gc<__il::Il2CppString>, isAdditive: bool, characteristics: u32, name: __il::Gc<__il::Il2CppString>, manufacturer: __il::Gc<__il::Il2CppString>, serialNumber: __il::Gc<__il::Il2CppString>) -> u64;
            static fn Internal_SendHapticImpulse(deviceId: u32, actionId: u64, amplitude: f32, frequency: f32, duration: f32);
            static fn Internal_SendHapticImpulseNoISX(deviceId: u32, amplitude: f32, frequency: f32, duration: f32);
            static fn Internal_SetDpadBindingCustomValues(isLeft: bool, forceThreshold: f32, forceThresholdReleased: f32, centerRegion: f32, wedgeAngle: f32, isSticky: bool);
            static fn Internal_StopHaptics(deviceId: u32, actionId: u64);
            static fn Internal_StopHapticsNoISX(deviceId: u32);
            static fn Internal_SuggestBindings(interactionProfile: __il::Gc<__il::Il2CppString>, serializedBindings: __il::Gc<__il::Il2CppArray<crate::UnityEngine::XR::OpenXR::Input::OpenXRInput_SerializedBinding>>, serializedBindingCount: u32) -> bool;
            static fn Internal_TryGetInputSourceName(deviceId: u32, actionId: u64, index: u32, flags: u32, outName: __il::ByRefMut<__il::Gc<__il::Il2CppString>>) -> bool;
            static fn Internal_TryGetInputSourceNamePtr(deviceId: u32, actionId: u64, index: u32, flags: u32, outName: __il::ByRefMut<crate::System::IntPtr>) -> bool;
            static fn Internal_TrySetControllerLateLatchAction(deviceId: u32, actionId: u64) -> bool;
            static fn RegisterDevices(actionMaps: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::XR::OpenXR::Features::OpenXRInteractionFeature_ActionMapConfig>>>, isAdditive: bool) -> bool;
            static fn RegisterLayouts();
            static fn SanitizeCharForOpenXRPath(c: __il::Il2CppChar) -> __il::Il2CppChar;
            static fn SanitizeStringForOpenXRPath(input: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn SendHapticImpulse_InputActionReference_InputDevice0(actionRef: __il::Gc<crate::UnityEngine::InputSystem::InputActionReference>, amplitude: f32, duration: f32, inputDevice: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>) = "SendHapticImpulse";
            static fn SendHapticImpulse_InputActionReference_f32_InputDevice1(actionRef: __il::Gc<crate::UnityEngine::InputSystem::InputActionReference>, amplitude: f32, frequency: f32, duration: f32, inputDevice: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>) = "SendHapticImpulse";
            static fn SendHapticImpulse_InputAction_InputDevice2(action: __il::Gc<crate::UnityEngine::InputSystem::InputAction>, amplitude: f32, duration: f32, inputDevice: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>) = "SendHapticImpulse";
            static fn SendHapticImpulse_InputAction_f32_InputDevice3(action: __il::Gc<crate::UnityEngine::InputSystem::InputAction>, amplitude: f32, frequency: f32, duration: f32, inputDevice: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>) = "SendHapticImpulse";
            static fn SendHapticImpulse_InputDevice_f32_4(device: crate::UnityEngine::XR::InputDevice, amplitude: f32, frequency: f32, duration: f32) = "SendHapticImpulse";
            static fn SetDpadBindingCustomValues();
            static fn StopHapticImpulse(device: crate::UnityEngine::XR::InputDevice);
            static fn StopHaptics_InputAction1(inputAction: __il::Gc<crate::UnityEngine::InputSystem::InputAction>, inputDevice: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>) = "StopHaptics";
            static fn StopHaptics_InputActionReference0(actionRef: __il::Gc<crate::UnityEngine::InputSystem::InputActionReference>, inputDevice: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>) = "StopHaptics";
            static fn TryGetInputSourceName(inputAction: __il::Gc<crate::UnityEngine::InputSystem::InputAction>, index: i32, name: __il::ByRefMut<__il::Gc<__il::Il2CppString>>, flags: crate::UnityEngine::XR::OpenXR::Input::OpenXRInput_InputSourceNameFlags, inputDevice: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>) -> bool;
            static fn TrySetControllerLateLatchAction_InputAction0(inputAction: __il::Gc<crate::UnityEngine::InputSystem::InputAction>) -> bool = "TrySetControllerLateLatchAction";
            static fn TrySetControllerLateLatchAction_InputDevice_Il2CppString2(device: crate::UnityEngine::XR::InputDevice, usageName: __il::Gc<__il::Il2CppString>) -> bool = "TrySetControllerLateLatchAction";
            static fn TrySetControllerLateLatchAction_InputDevice_InputFeatureUsage1(device: crate::UnityEngine::XR::InputDevice, usage: crate::UnityEngine::XR::InputFeatureUsage) -> bool = "TrySetControllerLateLatchAction";
            static fn UserPathToDeviceName(userPath: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn ValidateActionMapConfig(interactionFeature: __il::Gc<crate::UnityEngine::XR::OpenXR::Features::OpenXRInteractionFeature>, actionMapConfig: __il::Gc<crate::UnityEngine::XR::OpenXR::Features::OpenXRInteractionFeature_ActionMapConfig>) -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+XR+OpenXR+Input+OpenXRInput+GetInternalDeviceIdCommand")]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR.Input", "OpenXRInput/GetInternalDeviceIdCommand", feature = "UnityEngine+XR+OpenXR+Input+OpenXRInput+GetInternalDeviceIdCommand")]
    struct OpenXRInput_GetInternalDeviceIdCommand, default = zeroed {
        implements {
            crate::UnityEngine::InputSystem::LowLevel::IInputDeviceCommandInfo,
        }
        fields {
            __cordl_padding: crate::__cordl::Padding<12, u32>,
        }
        accessors {
            safe fn baseCommand, set_baseCommand: crate::UnityEngine::InputSystem::LowLevel::InputDeviceCommand = 0x0;
            safe fn deviceId, set_deviceId: u32 = 0x8;
        }
        consts {
            k_BaseCommandSizeSize: i32 = 8i32;
            k_Size: i32 = 12i32;
        }
        methods {
            static fn Create() -> crate::UnityEngine::XR::OpenXR::Input::OpenXRInput_GetInternalDeviceIdCommand;
            static fn get_Type() -> crate::UnityEngine::InputSystem::Utilities::FourCC;
            inst fn get_typeStatic() -> crate::UnityEngine::InputSystem::Utilities::FourCC;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+XR+OpenXR+Input+OpenXRInput+InputSourceNameFlags")]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR.Input", "OpenXRInput/InputSourceNameFlags")]
    enum OpenXRInput_InputSourceNameFlags: i32 {
        UserPath = 1i32,
        InteractionProfile = 2i32,
        Component = 4i32,
        All = 7i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+XR+OpenXR+Input+OpenXRInput+SerializedBinding")]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR.Input", "OpenXRInput/SerializedBinding", feature = "UnityEngine+XR+OpenXR+Input+OpenXRInput+SerializedBinding")]
    struct OpenXRInput_SerializedBinding {
        fields {
            pub actionId: u64,
            pub path: __il::Gc<__il::Il2CppString>,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+XR+OpenXR+Input+OpenXRInput+SerializedGuid")]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR.Input", "OpenXRInput/SerializedGuid", feature = "UnityEngine+XR+OpenXR+Input+OpenXRInput+SerializedGuid")]
    struct OpenXRInput_SerializedGuid, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<16, u64>,
        }
        accessors {
            unsafe fn guid, set_guid: crate::System::Guid = 0x0;
            safe fn ulong1, set_ulong1: u64 = 0x0;
            safe fn ulong2, set_ulong2: u64 = 0x8;
        }
    }
}
