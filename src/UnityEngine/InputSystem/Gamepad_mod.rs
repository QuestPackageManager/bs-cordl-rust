use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Gamepad")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "Gamepad", feature = "UnityEngine+InputSystem+Gamepad")]
    class Gamepad: crate::UnityEngine::InputSystem::InputDevice {
        implements {
            crate::UnityEngine::InputSystem::Haptics::IDualMotorRumble,
            crate::UnityEngine::InputSystem::Haptics::IHaptics,
        }
        fields {
            pub _buttonWest_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>,
            pub _buttonNorth_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>,
            pub _buttonSouth_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>,
            pub _buttonEast_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>,
            pub _leftStickButton_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>,
            pub _rightStickButton_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>,
            pub _startButton_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>,
            pub _selectButton_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>,
            pub _dpad_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::DpadControl>,
            pub _leftShoulder_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>,
            pub _rightShoulder_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>,
            pub _leftStick_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::StickControl>,
            pub _rightStick_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::StickControl>,
            pub _leftTrigger_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>,
            pub _rightTrigger_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>,
            pub m_Rumble: crate::UnityEngine::InputSystem::Haptics::DualMotorRumble,
        }
        methods {
            virtual(13) fn FinishSetup();
            virtual(17) fn MakeCurrent();
            ctor fn New();
            virtual(18) fn OnAdded();
            virtual(19) fn OnRemoved();
            virtual(26) fn PauseHaptics();
            virtual(28) fn ResetHaptics();
            virtual(27) fn ResumeHaptics();
            virtual(29) fn SetMotorSpeeds(lowFrequency: f32, highFrequency: f32);
            inst fn _ctor() = ".ctor";
            inst fn get_Item(button: crate::UnityEngine::InputSystem::LowLevel::GamepadButton) -> __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>;
            inst fn get_aButton() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>;
            static fn get_all() -> crate::UnityEngine::InputSystem::Utilities::ReadOnlyArray_1<__il::Gc<crate::UnityEngine::InputSystem::Gamepad>>;
            inst fn get_bButton() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>;
            inst fn get_buttonEast() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>;
            inst fn get_buttonNorth() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>;
            inst fn get_buttonSouth() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>;
            inst fn get_buttonWest() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>;
            inst fn get_circleButton() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>;
            inst fn get_crossButton() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>;
            static fn get_current() -> __il::Gc<crate::UnityEngine::InputSystem::Gamepad>;
            inst fn get_dpad() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::DpadControl>;
            inst fn get_leftShoulder() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>;
            inst fn get_leftStick() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::StickControl>;
            inst fn get_leftStickButton() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>;
            inst fn get_leftTrigger() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>;
            inst fn get_rightShoulder() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>;
            inst fn get_rightStick() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::StickControl>;
            inst fn get_rightStickButton() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>;
            inst fn get_rightTrigger() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>;
            inst fn get_selectButton() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>;
            inst fn get_squareButton() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>;
            inst fn get_startButton() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>;
            inst fn get_triangleButton() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>;
            inst fn get_xButton() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>;
            inst fn get_yButton() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>;
            inst fn set_buttonEast(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>);
            inst fn set_buttonNorth(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>);
            inst fn set_buttonSouth(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>);
            inst fn set_buttonWest(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>);
            static fn set_current(value: __il::Gc<crate::UnityEngine::InputSystem::Gamepad>);
            inst fn set_dpad(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::DpadControl>);
            inst fn set_leftShoulder(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>);
            inst fn set_leftStick(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::StickControl>);
            inst fn set_leftStickButton(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>);
            inst fn set_leftTrigger(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>);
            inst fn set_rightShoulder(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>);
            inst fn set_rightStick(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::StickControl>);
            inst fn set_rightStickButton(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>);
            inst fn set_rightTrigger(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>);
            inst fn set_selectButton(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>);
            inst fn set_startButton(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>);
        }
    }
}
