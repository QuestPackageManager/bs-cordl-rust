use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+TouchScreenTextEditorEventHandler")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "TouchScreenTextEditorEventHandler", feature = "UnityEngine+UIElements+TouchScreenTextEditorEventHandler")]
    class TouchScreenTextEditorEventHandler: crate::UnityEngine::UIElements::TextEditorEventHandler {
        fields {
            pub m_TouchKeyboardPoller: __il::Gc<crate::UnityEngine::UIElements::IVisualElementScheduledItem>,
            pub m_TouchKeyboardAllowsInPlaceEditing: bool,
            pub m_IsClicking: bool,
        }
        methods {
            inst fn CloseTouchScreenKeyboard();
            inst fn DoPollTouchScreenKeyboard();
            virtual(6) fn HandleEventBubbleUp(evt: __il::Gc<crate::UnityEngine::UIElements::EventBase>);
            ctor fn New(textElement: __il::Gc<crate::UnityEngine::UIElements::TextElement>, editingUtilities: __il::Gc<crate::UnityEngine::TextEditingUtilities>);
            inst fn OnFocusInEvent();
            inst fn OnFocusOutEvent(evt: __il::Gc<crate::UnityEngine::UIElements::FocusOutEvent>);
            inst fn OnPointerDownEvent();
            inst fn OnPointerUpEvent(evt: __il::Gc<crate::UnityEngine::UIElements::PointerUpEvent>);
            inst fn OpenTouchScreenKeyboard();
            inst fn PollTouchScreenKeyboard();
            inst fn UpdateStringPositionFromKeyboard();
            inst fn _ctor(textElement: __il::Gc<crate::UnityEngine::UIElements::TextElement>, editingUtilities: __il::Gc<crate::UnityEngine::TextEditingUtilities>) = ".ctor";
            static fn get_Frame() -> i64;
            static fn set_Frame(value: i64);
            static fn set_activeTouchScreenKeyboard(value: __il::Gc<crate::UnityEngine::TouchScreenKeyboard>);
        }
    }
}
