use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputForUI+InputEventPartialProvider")]
cordl_type! {
    #[il2cpp("UnityEngine.InputForUI", "InputEventPartialProvider", feature = "UnityEngine+InputForUI+InputEventPartialProvider")]
    class InputEventPartialProvider: __il::Il2CppObject {
        implements {
            crate::UnityEngine::InputForUI::IEventProviderImpl,
        }
        fields {
            pub _ev: __il::Gc<crate::UnityEngine::Event>,
            pub _operatingSystemFamily: crate::UnityEngine::OperatingSystemFamily,
            pub _keyboardButtonsState: crate::UnityEngine::InputForUI::KeyEvent_ButtonsState,
            pub _eventModifiers: crate::UnityEngine::InputForUI::EventModifiers,
            pub _sendNavigationEventOnTabKey: bool,
            pub _IMGUICommandToInputForUICommandType: __il::Gc<crate::System::Collections::Generic::IDictionary_2<__il::Gc<__il::Il2CppString>, crate::UnityEngine::InputForUI::CommandEvent_Command>>,
        }
        methods {
            inst fn GetTimestamp(ev: __il::ByRef<__il::Gc<crate::UnityEngine::Event>>) -> crate::Unity::IntegerTime::DiscreteTime;
            inst fn Initialize();
            ctor fn New();
            inst fn OnFocusChanged(focus: bool);
            inst fn RequestCurrentState(_cordl_type: crate::UnityEngine::InputForUI::Event_Type) -> bool;
            inst fn SendNextOrPreviousNavigationEventOnTabKeyDownEvent(ev: __il::ByRef<__il::Gc<crate::UnityEngine::Event>>);
            inst fn Shutdown();
            inst fn ToCommandEvent(ev: __il::ByRef<__il::Gc<crate::UnityEngine::Event>>) -> crate::UnityEngine::InputForUI::CommandEvent;
            inst fn ToKeyEvent(ev: __il::ByRef<__il::Gc<crate::UnityEngine::Event>>) -> crate::UnityEngine::InputForUI::KeyEvent;
            inst fn ToTextInputEvent(ev: __il::ByRef<__il::Gc<crate::UnityEngine::Event>>) -> crate::UnityEngine::InputForUI::TextInputEvent;
            inst fn Update();
            inst fn UpdateEventModifiers(ev: __il::ByRef<__il::Gc<crate::UnityEngine::Event>>);
            inst fn _ctor() = ".ctor";
        }
    }
}
