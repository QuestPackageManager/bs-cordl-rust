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
