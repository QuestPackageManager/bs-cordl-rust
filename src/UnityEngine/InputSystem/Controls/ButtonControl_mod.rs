use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Controls+ButtonControl")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Controls", "ButtonControl", feature = "UnityEngine+InputSystem+Controls+ButtonControl")]
    class ButtonControl: crate::UnityEngine::InputSystem::Controls::AxisControl, fields_at = 0x12c {
        fields {
            pub m_NeedsToCheckFramePress: bool,
            pub m_UpdateCountLastPressed: u32,
            pub m_UpdateCountLastReleased: u32,
            pub m_LastUpdateWasPress: bool,
            pub _needsToCheckFramePress_k__BackingField: bool,
            pub pressPoint: f32,
        }
        consts {
            kMinButtonPressPoint: f32 = 0.0001f32;
        }
        methods {
            inst fn BeginTestingForFramePresses(currentlyPressed: bool, pressedLastFrame: bool);
            inst fn IsValueConsideredPressed(value: f32) -> bool;
            ctor fn New();
            inst fn UpdateWasPressed();
            inst fn _ctor() = ".ctor";
            inst fn get_isPressed() -> bool;
            inst fn get_needsToCheckFramePress() -> bool;
            inst fn get_pressPointOrDefault() -> f32;
            inst fn get_wasPressedThisFrame() -> bool;
            inst fn get_wasReleasedThisFrame() -> bool;
            inst fn set_needsToCheckFramePress(value: bool);
        }
    }
}
