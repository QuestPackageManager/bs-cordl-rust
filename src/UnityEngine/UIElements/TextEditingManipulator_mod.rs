use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+TextEditingManipulator")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "TextEditingManipulator", feature = "UnityEngine+UIElements+TextEditingManipulator")]
    class TextEditingManipulator: __il::Il2CppObject {
        fields {
            pub m_TextElement: __il::Gc<crate::UnityEngine::UIElements::TextElement>,
            pub m_TouchScreenEditingEventHandler: __il::Gc<crate::UnityEngine::UIElements::TextEditorEventHandler>,
            pub m_KeyboardEditingEventHandler: __il::Gc<crate::UnityEngine::UIElements::TextEditorEventHandler>,
            pub editingUtilities: __il::Gc<crate::UnityEngine::TextEditingUtilities>,
            pub m_HardwareKeyboardPoller: __il::Gc<crate::UnityEngine::UIElements::IVisualElementScheduledItem>,
        }
        methods {
            inst fn HandleEventBubbleUp(evt: __il::Gc<crate::UnityEngine::UIElements::EventBase>);
            ctor fn New(textElement: __il::Gc<crate::UnityEngine::UIElements::TextElement>);
            inst fn OnFocusInEvent();
            inst fn OnFocusOutEvent();
            inst fn Reset();
            inst fn UpdateTextEditorEventHandler();
            inst fn _OnFocusInEvent_b__21_0() = "<OnFocusInEvent>b__21_0";
            inst fn _ctor(textElement: __il::Gc<crate::UnityEngine::UIElements::TextElement>) = ".ctor";
            inst fn get_keyboardCanBeUsed() -> bool;
            inst fn get_keyboardEditingEventHandler() -> __il::Gc<crate::UnityEngine::UIElements::TextEditorEventHandler>;
            inst fn get_touchScreenCanBeUsed() -> bool;
            inst fn get_touchScreenEditingEventHandler() -> __il::Gc<crate::UnityEngine::UIElements::TextEditorEventHandler>;
            inst fn get_touchScreenTextFieldChanged() -> bool;
            inst fn set_keyboardEditingEventHandler(value: __il::Gc<crate::UnityEngine::UIElements::TextEditorEventHandler>);
            inst fn set_touchScreenEditingEventHandler(value: __il::Gc<crate::UnityEngine::UIElements::TextEditorEventHandler>);
        }
    }
}
