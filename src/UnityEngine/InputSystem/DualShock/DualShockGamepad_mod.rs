use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+DualShock+DualShockGamepad")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.DualShock", "DualShockGamepad", feature = "UnityEngine+InputSystem+DualShock+DualShockGamepad")]
    class DualShockGamepad: crate::UnityEngine::InputSystem::Gamepad {
        implements {
            crate::UnityEngine::InputSystem::DualShock::IDualShockHaptics,
            crate::UnityEngine::InputSystem::Haptics::IDualMotorRumble,
            crate::UnityEngine::InputSystem::Haptics::IHaptics,
        }
        fields {
            pub _touchpadButton_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>,
            pub _optionsButton_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>,
            pub _shareButton_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>,
            pub _L1_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>,
            pub _R1_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>,
            pub _L2_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>,
            pub _R2_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>,
            pub _L3_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>,
            pub _R3_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>,
            pub _hidDescriptor_k__BackingField: crate::UnityEngine::InputSystem::HID::HID_HIDDeviceDescriptor,
        }
        methods {
            virtual(13) fn FinishSetup();
            virtual(17) fn MakeCurrent();
            ctor fn New();
            virtual(19) fn OnRemoved();
            virtual(31) fn SetLightBarColor(color: crate::UnityEngine::Color);
            inst fn _ctor() = ".ctor";
            inst fn get_L1() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>;
            inst fn get_L2() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>;
            inst fn get_L3() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>;
            inst fn get_R1() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>;
            inst fn get_R2() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>;
            inst fn get_R3() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>;
            static fn get_current() -> __il::Gc<crate::UnityEngine::InputSystem::DualShock::DualShockGamepad>;
            inst fn get_hidDescriptor() -> crate::UnityEngine::InputSystem::HID::HID_HIDDeviceDescriptor;
            inst fn get_optionsButton() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>;
            inst fn get_shareButton() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>;
            inst fn get_touchpadButton() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>;
            inst fn set_L1(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>);
            inst fn set_L2(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>);
            inst fn set_L3(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>);
            inst fn set_R1(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>);
            inst fn set_R2(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>);
            inst fn set_R3(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>);
            static fn set_current(value: __il::Gc<crate::UnityEngine::InputSystem::DualShock::DualShockGamepad>);
            inst fn set_hidDescriptor(value: crate::UnityEngine::InputSystem::HID::HID_HIDDeviceDescriptor);
            inst fn set_optionsButton(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>);
            inst fn set_shareButton(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>);
            inst fn set_touchpadButton(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>);
        }
    }
}
