use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+DefaultEventSystem")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "DefaultEventSystem", feature = "UnityEngine+UIElements+DefaultEventSystem")]
    class DefaultEventSystem: __il::Il2CppObject {
        fields {
            pub m_FocusedPanel: __il::Gc<crate::UnityEngine::UIElements::BaseRuntimePanel>,
            pub m_PreviousFocusedPanel: __il::Gc<crate::UnityEngine::UIElements::BaseRuntimePanel>,
            pub m_PreviousFocusedElement: __il::Gc<crate::UnityEngine::UIElements::Focusable>,
            pub m_LegacyInputProcessor: __il::Gc<crate::UnityEngine::UIElements::DefaultEventSystem_LegacyInputProcessor>,
            pub m_InputForUIProcessor: __il::Gc<crate::UnityEngine::UIElements::DefaultEventSystem_InputForUIProcessor>,
            pub m_IsInputReady: bool,
            pub m_UseInputForUI: bool,
            pub m_IsInputForUIActive: bool,
            pub verbose: bool,
            pub logToGameScreen: bool,
            pub m_LogLabel: __il::Gc<crate::UnityEngine::UIElements::Label>,
            pub m_LogLines: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+DefaultEventSystem+FocusBasedEventSequenceContext")]
            pub FocusBasedEventSequenceContext = crate::UnityEngine::UIElements::DefaultEventSystem_FocusBasedEventSequenceContext;
            #[cfg(feature = "UnityEngine+UIElements+DefaultEventSystem+InputForUIProcessor")]
            pub InputForUIProcessor = crate::UnityEngine::UIElements::DefaultEventSystem_InputForUIProcessor;
            #[cfg(feature = "UnityEngine+UIElements+DefaultEventSystem+LegacyInputProcessor")]
            pub LegacyInputProcessor = crate::UnityEngine::UIElements::DefaultEventSystem_LegacyInputProcessor;
            #[cfg(feature = "UnityEngine+UIElements+DefaultEventSystem+UpdateMode")]
            pub UpdateMode = crate::UnityEngine::UIElements::DefaultEventSystem_UpdateMode;
        }
        methods {
            inst fn FocusBasedEventSequence() -> crate::UnityEngine::UIElements::DefaultEventSystem_FocusBasedEventSequenceContext;
            inst fn InitInputProcessor();
            inst fn Log(o: __il::Gc<__il::Il2CppObject>);
            inst fn LogToGameScreen(s: __il::Gc<__il::Il2CppString>);
            inst fn LogWarning(o: __il::Gc<__il::Il2CppObject>);
            static fn MakePenEvent(pen: crate::UnityEngine::PenData, modifiers: crate::UnityEngine::EventModifiers, targetDisplay: i32) -> __il::Gc<crate::UnityEngine::UIElements::EventBase>;
            static fn MakeTouchEvent(touch: crate::UnityEngine::Touch, modifiers: crate::UnityEngine::EventModifiers, targetDisplay: i32) -> __il::Gc<crate::UnityEngine::UIElements::EventBase>;
            ctor fn New();
            inst fn OnFocusEvent(panel: __il::Gc<crate::UnityEngine::UIElements::RuntimePanel>, evt: __il::Gc<crate::UnityEngine::UIElements::FocusEvent>);
            inst fn RemoveInputProcessor();
            inst fn SendFocusBasedEvent<TArg>(evtFactory: __il::Gc<crate::System::Func_2<TArg, __il::Gc<crate::UnityEngine::UIElements::EventBase>>>, arg: TArg);
            inst fn SendPositionBasedEvent<TArg>(mousePosition: crate::UnityEngine::Vector3, delta: crate::UnityEngine::Vector3, pointerId: i32, targetDisplay: crate::System::Nullable_1<i32>, evtFactory: __il::Gc<crate::System::Func_4<crate::UnityEngine::Vector3, crate::UnityEngine::Vector3, TArg, __il::Gc<crate::UnityEngine::UIElements::EventBase>>>, arg: TArg, deselectIfNoTarget: bool);
            inst fn ShouldIgnoreEventsOnAppNotFocused() -> bool;
            inst fn Update(updateMode: crate::UnityEngine::UIElements::DefaultEventSystem_UpdateMode);
            inst fn UpdateFocusedPanel(runtimePanel: __il::Gc<crate::UnityEngine::UIElements::BaseRuntimePanel>);
            inst fn _ctor() = ".ctor";
            inst fn get_focusedPanel() -> __il::Gc<crate::UnityEngine::UIElements::BaseRuntimePanel>;
            inst fn get_inputForUIProcessor() -> __il::Gc<crate::UnityEngine::UIElements::DefaultEventSystem_InputForUIProcessor>;
            inst fn get_isAppFocused() -> bool;
            inst fn get_legacyInputProcessor() -> __il::Gc<crate::UnityEngine::UIElements::DefaultEventSystem_LegacyInputProcessor>;
            inst fn set_focusedPanel(value: __il::Gc<crate::UnityEngine::UIElements::BaseRuntimePanel>);
            inst fn set_isInputReady(value: bool);
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+UIElements+DefaultEventSystem+FocusBasedEventSequenceContext"
)]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "DefaultEventSystem/FocusBasedEventSequenceContext", feature = "UnityEngine+UIElements+DefaultEventSystem+FocusBasedEventSequenceContext")]
    struct DefaultEventSystem_FocusBasedEventSequenceContext {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub es: __il::Gc<crate::UnityEngine::UIElements::DefaultEventSystem>,
        }
        methods {
            inst fn Dispose();
            inst fn _ctor(es: __il::Gc<crate::UnityEngine::UIElements::DefaultEventSystem>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+DefaultEventSystem+InputForUIProcessor")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "DefaultEventSystem/InputForUIProcessor", feature = "UnityEngine+UIElements+DefaultEventSystem+InputForUIProcessor")]
    class DefaultEventSystem_InputForUIProcessor: __il::Il2CppObject {
        fields {
            pub m_EventSystem: __il::Gc<crate::UnityEngine::UIElements::DefaultEventSystem>,
            pub m_LastPointerTimestamp: crate::Unity::IntegerTime::DiscreteTime,
            pub m_NextPointerTimestamp: crate::Unity::IntegerTime::DiscreteTime,
            pub m_EventList: __il::Gc<crate::System::Collections::Generic::Queue_1<crate::UnityEngine::InputForUI::Event>>,
        }
        methods {
            inst fn GetModifiers(eventModifiers: crate::UnityEngine::InputForUI::EventModifiers) -> crate::UnityEngine::EventModifiers;
            ctor fn New(eventSystem: __il::Gc<crate::UnityEngine::UIElements::DefaultEventSystem>);
            inst fn OnEvent(ev: __il::ByRef<crate::UnityEngine::InputForUI::Event>) -> bool;
            inst fn ProcessCommandEvent(commandEvent: crate::UnityEngine::InputForUI::CommandEvent);
            inst fn ProcessIMECompositionEvent(compositionEvent: crate::UnityEngine::InputForUI::IMECompositionEvent);
            inst fn ProcessInputForUIEvents();
            inst fn ProcessKeyEvent(keyEvent: crate::UnityEngine::InputForUI::KeyEvent);
            inst fn ProcessNavigationEvent(navigationEvent: crate::UnityEngine::InputForUI::NavigationEvent);
            inst fn ProcessPointerEvent(pointerEvent: crate::UnityEngine::InputForUI::PointerEvent);
            inst fn ProcessTextInputEvent(textInputEvent: crate::UnityEngine::InputForUI::TextInputEvent);
            inst fn _ctor(eventSystem: __il::Gc<crate::UnityEngine::UIElements::DefaultEventSystem>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+DefaultEventSystem+LegacyInputProcessor")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "DefaultEventSystem/LegacyInputProcessor", feature = "UnityEngine+UIElements+DefaultEventSystem+LegacyInputProcessor")]
    class DefaultEventSystem_LegacyInputProcessor: __il::Il2CppObject {
        fields {
            pub m_SendingTouchEvents: bool,
            pub m_SendingPenEvent: bool,
            pub m_CurrentModifiers: crate::UnityEngine::EventModifiers,
            pub m_LastMousePressButton: i32,
            pub m_NextMousePressTime: f32,
            pub m_LastMouseClickCount: i32,
            pub m_LastMousePosition: crate::UnityEngine::Vector2,
            pub m_MouseProcessedAtLeastOnce: bool,
            pub m_Input: __il::Gc<crate::UnityEngine::UIElements::DefaultEventSystem_LegacyInputProcessor_IInput>,
            pub m_Event: __il::Gc<crate::UnityEngine::Event>,
            pub m_EventSystem: __il::Gc<crate::UnityEngine::UIElements::DefaultEventSystem>,
            pub m_ConsecutiveMoveCount: i32,
            pub m_LastMoveVector: crate::UnityEngine::Vector2,
            pub m_PrevActionTime: f32,
            pub m_IsMoveFromKeyboard: bool,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+DefaultEventSystem+LegacyInputProcessor+IInput")]
            IInput = crate::UnityEngine::UIElements::DefaultEventSystem_LegacyInputProcessor_IInput;
            #[cfg(feature = "UnityEngine+UIElements+DefaultEventSystem+LegacyInputProcessor+Input")]
            pub Input = crate::UnityEngine::UIElements::DefaultEventSystem_LegacyInputProcessor_Input;
            #[cfg(feature = "UnityEngine+UIElements+DefaultEventSystem+LegacyInputProcessor+NoInput")]
            pub NoInput = crate::UnityEngine::UIElements::DefaultEventSystem_LegacyInputProcessor_NoInput;
        }
        methods {
            inst fn GetDefaultInput() -> __il::Gc<crate::UnityEngine::UIElements::DefaultEventSystem_LegacyInputProcessor_IInput>;
            inst fn GetRawMoveVector() -> crate::UnityEngine::Vector2;
            ctor fn New(eventSystem: __il::Gc<crate::UnityEngine::UIElements::DefaultEventSystem>);
            inst fn ProcessLegacyInputEvents();
            inst fn ProcessMouseEvents();
            inst fn ProcessPenEvents() -> bool;
            inst fn ProcessTabEvent(e: __il::Gc<crate::UnityEngine::Event>, modifiers: crate::UnityEngine::EventModifiers);
            inst fn ProcessTouchEvents() -> bool;
            inst fn SendIMGUIEvents();
            inst fn SendInputEvents();
            inst fn ShouldSendMoveFromInput() -> bool;
            inst fn _ctor(eventSystem: __il::Gc<crate::UnityEngine::UIElements::DefaultEventSystem>) = ".ctor";
            inst fn get_input() -> __il::Gc<crate::UnityEngine::UIElements::DefaultEventSystem_LegacyInputProcessor_IInput>;
            inst fn get_m_CurrentPointerModifiers() -> crate::UnityEngine::EventModifiers;
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+UIElements+DefaultEventSystem+LegacyInputProcessor+IInput"
)]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "DefaultEventSystem/LegacyInputProcessor/IInput", feature = "UnityEngine+UIElements+DefaultEventSystem+LegacyInputProcessor+IInput")]
    interface DefaultEventSystem_LegacyInputProcessor_IInput {
        methods {
            virtual(2) fn ClearLastPenContactEvent();
            virtual(1) fn GetAxisRaw(axis: __il::Gc<__il::Il2CppString>) -> f32;
            virtual(0) fn GetButtonDown(button: __il::Gc<__il::Il2CppString>) -> bool;
            virtual(3) fn GetLastPenContactEvent() -> crate::UnityEngine::PenData;
            virtual(7) fn GetMouseButtonDown(button: i32) -> bool;
            virtual(8) fn GetMouseButtonUp(button: i32) -> bool;
            virtual(5) fn GetTouch(index: i32) -> crate::UnityEngine::Touch;
            virtual(11) fn get_anyKey() -> bool;
            virtual(13) fn get_doubleClickTime() -> f32;
            virtual(10) fn get_mouseButtonCount() -> i32;
            virtual(9) fn get_mousePosition() -> crate::UnityEngine::Vector3;
            virtual(6) fn get_mousePresent() -> bool;
            virtual(4) fn get_touchCount() -> i32;
            virtual(12) fn get_unscaledTime() -> f32;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+DefaultEventSystem+LegacyInputProcessor+Input")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "DefaultEventSystem/LegacyInputProcessor/Input", feature = "UnityEngine+UIElements+DefaultEventSystem+LegacyInputProcessor+Input")]
    class DefaultEventSystem_LegacyInputProcessor_Input: __il::Il2CppObject {
        implements {
            crate::UnityEngine::UIElements::DefaultEventSystem_LegacyInputProcessor_IInput,
        }
        methods {
            inst fn ClearLastPenContactEvent();
            inst fn GetAxisRaw(axis: __il::Gc<__il::Il2CppString>) -> f32;
            inst fn GetButtonDown(button: __il::Gc<__il::Il2CppString>) -> bool;
            inst fn GetLastPenContactEvent() -> crate::UnityEngine::PenData;
            inst fn GetMouseButtonDown(button: i32) -> bool;
            inst fn GetMouseButtonUp(button: i32) -> bool;
            inst fn GetTouch(index: i32) -> crate::UnityEngine::Touch;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_anyKey() -> bool;
            inst fn get_doubleClickTime() -> f32;
            inst fn get_mouseButtonCount() -> i32;
            inst fn get_mousePosition() -> crate::UnityEngine::Vector3;
            inst fn get_mousePresent() -> bool;
            inst fn get_touchCount() -> i32;
            inst fn get_unscaledTime() -> f32;
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+UIElements+DefaultEventSystem+LegacyInputProcessor+NoInput"
)]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "DefaultEventSystem/LegacyInputProcessor/NoInput", feature = "UnityEngine+UIElements+DefaultEventSystem+LegacyInputProcessor+NoInput")]
    class DefaultEventSystem_LegacyInputProcessor_NoInput: __il::Il2CppObject {
        implements {
            crate::UnityEngine::UIElements::DefaultEventSystem_LegacyInputProcessor_IInput,
        }
        methods {
            inst fn ClearLastPenContactEvent();
            inst fn GetAxisRaw(axis: __il::Gc<__il::Il2CppString>) -> f32;
            inst fn GetButtonDown(button: __il::Gc<__il::Il2CppString>) -> bool;
            inst fn GetLastPenContactEvent() -> crate::UnityEngine::PenData;
            inst fn GetMouseButtonDown(button: i32) -> bool;
            inst fn GetMouseButtonUp(button: i32) -> bool;
            inst fn GetTouch(index: i32) -> crate::UnityEngine::Touch;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_anyKey() -> bool;
            inst fn get_doubleClickTime() -> f32;
            inst fn get_mouseButtonCount() -> i32;
            inst fn get_mousePosition() -> crate::UnityEngine::Vector3;
            inst fn get_mousePresent() -> bool;
            inst fn get_touchCount() -> i32;
            inst fn get_unscaledTime() -> f32;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+DefaultEventSystem+UpdateMode")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "DefaultEventSystem/UpdateMode")]
    enum DefaultEventSystem_UpdateMode: i32 {
        Always = 0i32,
        IgnoreIfAppNotFocused = 1i32,
    }
}
