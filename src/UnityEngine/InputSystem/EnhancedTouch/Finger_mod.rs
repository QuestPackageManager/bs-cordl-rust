use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+EnhancedTouch+Finger")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.EnhancedTouch", "Finger", feature = "UnityEngine+InputSystem+EnhancedTouch+Finger")]
    class Finger: __il::Il2CppObject {
        fields {
            pub _screen_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Touchscreen>,
            pub _index_k__BackingField: i32,
            pub m_StateHistory: __il::Gc<crate::UnityEngine::InputSystem::LowLevel::InputStateHistory_1<crate::UnityEngine::InputSystem::LowLevel::TouchState>>,
        }
        methods {
            inst fn FindTouch(uniqueId: u32) -> crate::UnityEngine::InputSystem::EnhancedTouch::Touch;
            inst fn GetTouchHistory(touch: crate::UnityEngine::InputSystem::EnhancedTouch::Touch) -> crate::UnityEngine::InputSystem::EnhancedTouch::TouchHistory;
            ctor fn New(screen: __il::Gc<crate::UnityEngine::InputSystem::Touchscreen>, index: i32, updateMask: crate::UnityEngine::InputSystem::LowLevel::InputUpdateType);
            inst fn OnTouchRecorded(record: crate::UnityEngine::InputSystem::LowLevel::InputStateHistory_Record);
            static fn ShouldRecordTouch(control: __il::Gc<crate::UnityEngine::InputSystem::InputControl>, _cordl_time: f64, eventPtr: crate::UnityEngine::InputSystem::LowLevel::InputEventPtr) -> bool;
            inst fn _ctor(screen: __il::Gc<crate::UnityEngine::InputSystem::Touchscreen>, index: i32, updateMask: crate::UnityEngine::InputSystem::LowLevel::InputUpdateType) = ".ctor";
            inst fn get_currentTouch() -> crate::UnityEngine::InputSystem::EnhancedTouch::Touch;
            inst fn get_index() -> i32;
            inst fn get_isActive() -> bool;
            inst fn get_lastTouch() -> crate::UnityEngine::InputSystem::EnhancedTouch::Touch;
            inst fn get_screen() -> __il::Gc<crate::UnityEngine::InputSystem::Touchscreen>;
            inst fn get_screenPosition() -> crate::UnityEngine::Vector2;
            inst fn get_touchHistory() -> crate::UnityEngine::InputSystem::EnhancedTouch::TouchHistory;
        }
    }
}
