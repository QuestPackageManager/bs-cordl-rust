use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+LowLevel+TouchState")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.LowLevel", "TouchState", feature = "UnityEngine+InputSystem+LowLevel+TouchState")]
    struct TouchState, default = zeroed {
        implements {
            crate::UnityEngine::InputSystem::LowLevel::IInputStateTypeInfo,
        }
        fields {
            __cordl_padding: crate::__cordl::Padding<56, u64>,
        }
        accessors {
            safe fn touchId, set_touchId: i32 = 0x0;
            safe fn position, set_position: crate::UnityEngine::Vector2 = 0x4;
            safe fn delta, set_delta: crate::UnityEngine::Vector2 = 0xc;
            safe fn pressure, set_pressure: f32 = 0x14;
            safe fn radius, set_radius: crate::UnityEngine::Vector2 = 0x18;
            safe fn phaseId, set_phaseId: u8 = 0x20;
            safe fn tapCount, set_tapCount: u8 = 0x21;
            safe fn displayIndex, set_displayIndex: u8 = 0x22;
            safe fn flags, set_flags: u8 = 0x23;
            safe fn updateStepCount, set_updateStepCount: u32 = 0x24;
            safe fn startTime, set_startTime: f64 = 0x28;
            safe fn startPosition, set_startPosition: crate::UnityEngine::Vector2 = 0x30;
        }
        consts {
            kSizeInBytes: i32 = 56i32;
        }
        methods {
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            static fn get_Format() -> crate::UnityEngine::InputSystem::Utilities::FourCC;
            inst fn get_beganInSameFrame() -> bool;
            inst fn get_format() -> crate::UnityEngine::InputSystem::Utilities::FourCC;
            inst fn get_isInProgress() -> bool;
            inst fn get_isIndirectTouch() -> bool;
            inst fn get_isNoneEndedOrCanceled() -> bool;
            inst fn get_isOrphanedPrimaryTouch() -> bool;
            inst fn get_isPrimaryTouch() -> bool;
            inst fn get_isTap() -> bool;
            inst fn get_isTapPress() -> bool;
            inst fn get_isTapRelease() -> bool;
            inst fn get_phase() -> crate::UnityEngine::InputSystem::TouchPhase;
            inst fn set_beganInSameFrame(value: bool);
            inst fn set_isIndirectTouch(value: bool);
            inst fn set_isOrphanedPrimaryTouch(value: bool);
            inst fn set_isPrimaryTouch(value: bool);
            inst fn set_isTap(value: bool);
            inst fn set_isTapPress(value: bool);
            inst fn set_isTapRelease(value: bool);
            inst fn set_phase(value: crate::UnityEngine::InputSystem::TouchPhase);
        }
    }
}
