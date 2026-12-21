use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputForUI+KeyEvent")]
cordl_type! {
    #[il2cpp("UnityEngine.InputForUI", "KeyEvent", feature = "UnityEngine+InputForUI+KeyEvent")]
    struct KeyEvent {
        implements {
            crate::UnityEngine::InputForUI::IEventProperties,
        }
        fields {
            pub _cordl_type: crate::UnityEngine::InputForUI::KeyEvent_Type,
            pub keyCode: crate::UnityEngine::KeyCode,
            pub buttonsState: crate::UnityEngine::InputForUI::KeyEvent_ButtonsState,
            pub _timestamp_k__BackingField: crate::Unity::IntegerTime::DiscreteTime,
            pub _eventSource_k__BackingField: crate::UnityEngine::InputForUI::EventSource,
            pub _playerId_k__BackingField: u32,
            pub _eventModifiers_k__BackingField: crate::UnityEngine::InputForUI::EventModifiers,
        }
        types {
            #[cfg(feature = "UnityEngine+InputForUI+KeyEvent+ButtonsState")]
            pub ButtonsState = crate::UnityEngine::InputForUI::KeyEvent_ButtonsState;
            #[cfg(feature = "UnityEngine+InputForUI+KeyEvent+Type")]
            pub Type = crate::UnityEngine::InputForUI::KeyEvent_Type;
        }
        methods {
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn get_eventModifiers() -> crate::UnityEngine::InputForUI::EventModifiers;
            inst fn get_eventSource() -> crate::UnityEngine::InputForUI::EventSource;
            inst fn set_eventModifiers(value: crate::UnityEngine::InputForUI::EventModifiers);
            inst fn set_eventSource(value: crate::UnityEngine::InputForUI::EventSource);
            inst fn set_playerId(value: u32);
            inst fn set_timestamp(value: crate::Unity::IntegerTime::DiscreteTime);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputForUI+KeyEvent+ButtonsState")]
cordl_type! {
    #[il2cpp("UnityEngine.InputForUI", "KeyEvent/ButtonsState", feature = "UnityEngine+InputForUI+KeyEvent+ButtonsState")]
    struct KeyEvent_ButtonsState {
        fields {
            pub buttons: crate::UnityEngine::InputForUI::KeyEvent_ButtonsState__buttons_e__FixedBuffer,
        }
        types {
            #[cfg(feature = "UnityEngine+InputForUI+KeyEvent+ButtonsState+_buttons_e__FixedBuffer")]
            pub _buttons_e__FixedBuffer = crate::UnityEngine::InputForUI::KeyEvent_ButtonsState__buttons_e__FixedBuffer;
        }
        methods {
            inst fn ClearUnchecked(index: u32);
            inst fn GetAllPressed() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::UnityEngine::KeyCode>>;
            inst fn GetUnchecked(index: u32) -> bool;
            inst fn IsPressed(keyCode: crate::UnityEngine::KeyCode) -> bool;
            inst fn Reset();
            inst fn SetPressed(keyCode: crate::UnityEngine::KeyCode, pressed: bool);
            inst fn SetUnchecked(index: u32);
            static fn ShouldBeProcessed(keyCode: crate::UnityEngine::KeyCode) -> bool;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputForUI+KeyEvent+ButtonsState+_buttons_e__FixedBuffer")]
cordl_type! {
    #[il2cpp("UnityEngine.InputForUI", "KeyEvent/ButtonsState/<buttons>e__FixedBuffer", feature = "UnityEngine+InputForUI+KeyEvent+ButtonsState+_buttons_e__FixedBuffer")]
    struct KeyEvent_ButtonsState__buttons_e__FixedBuffer, default = zeroed {
        fields {
            pub FixedElementField: u8,
            __cordl_padding: crate::__cordl::Padding<39, u8>,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputForUI+KeyEvent+Type")]
cordl_type! {
    #[il2cpp("UnityEngine.InputForUI", "KeyEvent/Type")]
    enum KeyEvent_Type: i32 {
        KeyPressed = 1i32,
        KeyReleased = 3i32,
        KeyRepeated = 2i32,
        State = 4i32,
    }
}
