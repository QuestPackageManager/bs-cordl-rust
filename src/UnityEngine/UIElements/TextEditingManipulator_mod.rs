use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+TextEditingManipulator")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "TextEditingManipulator", feature = "UnityEngine+UIElements+TextEditingManipulator")]
    class TextEditingManipulator: __il::Il2CppObject {
        fields {
            pub m_TextElement: __il::Gc<crate::UnityEngine::UIElements::TextElement>,
            pub m_EditingEventHandler: __il::Gc<crate::UnityEngine::UIElements::TextEditorEventHandler>,
            pub editingUtilities: __il::Gc<crate::UnityEngine::TextEditingUtilities>,
            pub m_TouchScreenTextFieldInitialized: bool,
            pub m_HardwareKeyboardPoller: __il::Gc<crate::UnityEngine::UIElements::IVisualElementScheduledItem>,
        }
        methods {
            inst fn HandleEventBubbleUp(evt: __il::Gc<crate::UnityEngine::UIElements::EventBase>);
            inst fn InitTextEditorEventHandler();
            ctor fn New(textElement: __il::Gc<crate::UnityEngine::UIElements::TextElement>);
            inst fn OnFocusInEvent();
            inst fn OnFocusOutEvent();
            inst fn Reset();
            inst fn _OnFocusInEvent_b__14_0() = "<OnFocusInEvent>b__14_0";
            inst fn _ctor(textElement: __il::Gc<crate::UnityEngine::UIElements::TextElement>) = ".ctor";
            inst fn get_editingEventHandler() -> __il::Gc<crate::UnityEngine::UIElements::TextEditorEventHandler>;
            inst fn get_touchScreenTextFieldChanged() -> bool;
            inst fn set_editingEventHandler(value: __il::Gc<crate::UnityEngine::UIElements::TextEditorEventHandler>);
        }
    }
}
