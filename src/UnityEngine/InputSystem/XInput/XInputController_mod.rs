use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+XInput+XInputController")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.XInput", "XInputController", feature = "UnityEngine+InputSystem+XInput+XInputController")]
    class XInputController: crate::UnityEngine::InputSystem::Gamepad {
        fields {
            pub _menu_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>,
            pub _view_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>,
            pub m_HaveParsedCapabilities: bool,
            pub m_SubType: crate::UnityEngine::InputSystem::XInput::XInputController_DeviceSubType,
            pub m_Flags: crate::UnityEngine::InputSystem::XInput::XInputController_DeviceFlags,
        }
        types {
            #[cfg(feature = "UnityEngine+InputSystem+XInput+XInputController+Capabilities")]
            pub Capabilities = crate::UnityEngine::InputSystem::XInput::XInputController_Capabilities;
            #[cfg(feature = "UnityEngine+InputSystem+XInput+XInputController+DeviceFlags")]
            pub DeviceFlags = crate::UnityEngine::InputSystem::XInput::XInputController_DeviceFlags;
            #[cfg(feature = "UnityEngine+InputSystem+XInput+XInputController+DeviceSubType")]
            pub DeviceSubType = crate::UnityEngine::InputSystem::XInput::XInputController_DeviceSubType;
            #[cfg(feature = "UnityEngine+InputSystem+XInput+XInputController+DeviceType")]
            pub DeviceType = crate::UnityEngine::InputSystem::XInput::XInputController_DeviceType;
        }
        methods {
            virtual(13) fn FinishSetup();
            ctor fn New();
            inst fn ParseCapabilities();
            inst fn _ctor() = ".ctor";
            inst fn get_flags() -> crate::UnityEngine::InputSystem::XInput::XInputController_DeviceFlags;
            inst fn get_menu() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>;
            inst fn get_subType() -> crate::UnityEngine::InputSystem::XInput::XInputController_DeviceSubType;
            inst fn get_view() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>;
            inst fn set_menu(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>);
            inst fn set_view(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+XInput+XInputController+Capabilities")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.XInput", "XInputController/Capabilities", feature = "UnityEngine+InputSystem+XInput+XInputController+Capabilities")]
    struct XInputController_Capabilities {
        fields {
            pub _cordl_type: crate::UnityEngine::InputSystem::XInput::XInputController_DeviceType,
            pub subType: crate::UnityEngine::InputSystem::XInput::XInputController_DeviceSubType,
            pub flags: crate::UnityEngine::InputSystem::XInput::XInputController_DeviceFlags,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+XInput+XInputController+DeviceFlags")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.XInput", "XInputController/DeviceFlags")]
    enum XInputController_DeviceFlags: i32 {
        ForceFeedbackSupported = 1i32,
        NoNavigation = 16i32,
        PluginModulesSupported = 8i32,
        VoiceSupported = 4i32,
        Wireless = 2i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+XInput+XInputController+DeviceSubType")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.XInput", "XInputController/DeviceSubType")]
    enum XInputController_DeviceSubType: i32 {
        ArcadePad = 19i32,
        ArcadeStick = 3i32,
        DancePad = 5i32,
        DrumKit = 8i32,
        FlightStick = 4i32,
        Gamepad = 1i32,
        Guitar = 6i32,
        GuitarAlternate = 7i32,
        GuitarBass = 11i32,
        Unknown = 0i32,
        Wheel = 2i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+XInput+XInputController+DeviceType")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.XInput", "XInputController/DeviceType")]
    enum XInputController_DeviceType: i32 {
        Gamepad = 0i32,
    }
}
