use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+EnhancedTouch+Touch")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.EnhancedTouch", "Touch", feature = "UnityEngine+InputSystem+EnhancedTouch+Touch")]
    struct Touch {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::InputSystem::EnhancedTouch::Touch>,
        }
        fields {
            pub m_Finger: __il::Gc<crate::UnityEngine::InputSystem::EnhancedTouch::Finger>,
            pub m_TouchRecord: crate::UnityEngine::InputSystem::LowLevel::InputStateHistory_1_Record<crate::UnityEngine::InputSystem::LowLevel::TouchState>,
        }
        types {
            #[cfg(feature = "UnityEngine+InputSystem+EnhancedTouch+Touch+ExtraDataPerTouchState")]
            pub ExtraDataPerTouchState = crate::UnityEngine::InputSystem::EnhancedTouch::Touch_ExtraDataPerTouchState;
            #[cfg(feature = "UnityEngine+InputSystem+EnhancedTouch+Touch+FingerAndTouchState")]
            pub FingerAndTouchState = crate::UnityEngine::InputSystem::EnhancedTouch::Touch_FingerAndTouchState;
            #[cfg(feature = "UnityEngine+InputSystem+EnhancedTouch+Touch+GlobalState")]
            pub GlobalState = crate::UnityEngine::InputSystem::EnhancedTouch::Touch_GlobalState;
        }
        methods {
            static fn AddTouchscreen(screen: __il::Gc<crate::UnityEngine::InputSystem::Touchscreen>);
            static fn BeginUpdate();
            static fn CreateGlobalState() -> crate::UnityEngine::InputSystem::EnhancedTouch::Touch_GlobalState;
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_Touch0(other: crate::UnityEngine::InputSystem::EnhancedTouch::Touch) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            static fn RemoveTouchscreen(screen: __il::Gc<crate::UnityEngine::InputSystem::Touchscreen>);
            static fn SaveAndResetState() -> __il::Gc<crate::UnityEngine::InputSystem::Utilities::ISavedState>;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(finger: __il::Gc<crate::UnityEngine::InputSystem::EnhancedTouch::Finger>, touchRecord: crate::UnityEngine::InputSystem::LowLevel::InputStateHistory_1_Record<crate::UnityEngine::InputSystem::LowLevel::TouchState>) = ".ctor";
            static fn add_onFingerDown(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::InputSystem::EnhancedTouch::Finger>>>);
            static fn add_onFingerMove(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::InputSystem::EnhancedTouch::Finger>>>);
            static fn add_onFingerUp(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::InputSystem::EnhancedTouch::Finger>>>);
            static fn get_activeFingers() -> crate::UnityEngine::InputSystem::Utilities::ReadOnlyArray_1<__il::Gc<crate::UnityEngine::InputSystem::EnhancedTouch::Finger>>;
            static fn get_activeTouches() -> crate::UnityEngine::InputSystem::Utilities::ReadOnlyArray_1<crate::UnityEngine::InputSystem::EnhancedTouch::Touch>;
            inst fn get_began() -> bool;
            inst fn get_delta() -> crate::UnityEngine::Vector2;
            inst fn get_displayIndex() -> i32;
            inst fn get_ended() -> bool;
            inst fn get_extraData() -> crate::UnityEngine::InputSystem::EnhancedTouch::Touch_ExtraDataPerTouchState as __il::ByRefMut<crate::UnityEngine::InputSystem::EnhancedTouch::Touch_ExtraDataPerTouchState>;
            inst fn get_finger() -> __il::Gc<crate::UnityEngine::InputSystem::EnhancedTouch::Finger>;
            static fn get_fingers() -> crate::UnityEngine::InputSystem::Utilities::ReadOnlyArray_1<__il::Gc<crate::UnityEngine::InputSystem::EnhancedTouch::Finger>>;
            inst fn get_history() -> crate::UnityEngine::InputSystem::EnhancedTouch::TouchHistory;
            inst fn get_inProgress() -> bool;
            inst fn get_isInProgress() -> bool;
            inst fn get_isTap() -> bool;
            static fn get_maxHistoryLengthPerFinger() -> i32;
            inst fn get_phase() -> crate::UnityEngine::InputSystem::TouchPhase;
            inst fn get_pressure() -> f32;
            inst fn get_radius() -> crate::UnityEngine::Vector2;
            inst fn get_screen() -> __il::Gc<crate::UnityEngine::InputSystem::Touchscreen>;
            inst fn get_screenPosition() -> crate::UnityEngine::Vector2;
            static fn get_screens() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::UnityEngine::InputSystem::Touchscreen>>>;
            inst fn get_startScreenPosition() -> crate::UnityEngine::Vector2;
            inst fn get_startTime() -> f64;
            inst fn get_state() -> crate::UnityEngine::InputSystem::LowLevel::TouchState as __il::ByRefMut<crate::UnityEngine::InputSystem::LowLevel::TouchState>;
            inst fn get_tapCount() -> i32;
            inst fn get_time() -> f64;
            inst fn get_touchId() -> i32;
            inst fn get_uniqueId() -> u32;
            inst fn get_updateStepCount() -> u32;
            inst fn get_valid() -> bool;
            static fn remove_onFingerDown(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::InputSystem::EnhancedTouch::Finger>>>);
            static fn remove_onFingerMove(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::InputSystem::EnhancedTouch::Finger>>>);
            static fn remove_onFingerUp(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::InputSystem::EnhancedTouch::Finger>>>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+EnhancedTouch+Touch+ExtraDataPerTouchState")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.EnhancedTouch", "Touch/ExtraDataPerTouchState", feature = "UnityEngine+InputSystem+EnhancedTouch+Touch+ExtraDataPerTouchState")]
    struct Touch_ExtraDataPerTouchState {
        fields {
            pub accumulatedDelta: crate::UnityEngine::Vector2,
            pub uniqueId: u32,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+EnhancedTouch+Touch+FingerAndTouchState")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.EnhancedTouch", "Touch/FingerAndTouchState", feature = "UnityEngine+InputSystem+EnhancedTouch+Touch+FingerAndTouchState")]
    struct Touch_FingerAndTouchState {
        fields {
            pub updateMask: crate::UnityEngine::InputSystem::LowLevel::InputUpdateType,
            pub fingers: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::InputSystem::EnhancedTouch::Finger>>>,
            pub activeFingers: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::InputSystem::EnhancedTouch::Finger>>>,
            pub activeTouches: __il::Gc<__il::Il2CppArray<crate::UnityEngine::InputSystem::EnhancedTouch::Touch>>,
            pub activeFingerCount: i32,
            pub activeTouchCount: i32,
            pub totalFingerCount: i32,
            pub lastId: u32,
            pub haveBuiltActiveTouches: bool,
            pub haveActiveTouchesNeedingRefreshNextUpdate: bool,
            pub activeTouchState: __il::Gc<crate::UnityEngine::InputSystem::LowLevel::InputStateHistory_1<crate::UnityEngine::InputSystem::LowLevel::TouchState>>,
        }
        methods {
            inst fn AddFingers(screen: __il::Gc<crate::UnityEngine::InputSystem::Touchscreen>);
            inst fn Destroy();
            inst fn RemoveFingers(screen: __il::Gc<crate::UnityEngine::InputSystem::Touchscreen>);
            inst fn UpdateActiveFingers();
            inst fn UpdateActiveTouches();
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+EnhancedTouch+Touch+GlobalState")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.EnhancedTouch", "Touch/GlobalState", feature = "UnityEngine+InputSystem+EnhancedTouch+Touch+GlobalState")]
    struct Touch_GlobalState {
        fields {
            pub touchscreens: crate::UnityEngine::InputSystem::Utilities::InlinedArray_1<__il::Gc<crate::UnityEngine::InputSystem::Touchscreen>>,
            pub historyLengthPerFinger: i32,
            pub onFingerDown: crate::UnityEngine::InputSystem::Utilities::CallbackArray_1<__il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::InputSystem::EnhancedTouch::Finger>>>>,
            pub onFingerMove: crate::UnityEngine::InputSystem::Utilities::CallbackArray_1<__il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::InputSystem::EnhancedTouch::Finger>>>>,
            pub onFingerUp: crate::UnityEngine::InputSystem::Utilities::CallbackArray_1<__il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::InputSystem::EnhancedTouch::Finger>>>>,
            pub playerState: crate::UnityEngine::InputSystem::EnhancedTouch::Touch_FingerAndTouchState,
        }
    }
}
