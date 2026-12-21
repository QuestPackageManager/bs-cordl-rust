use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+KeyboardTextEditorEventHandler")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "KeyboardTextEditorEventHandler", feature = "UnityEngine+UIElements+KeyboardTextEditorEventHandler")]
    class KeyboardTextEditorEventHandler: crate::UnityEngine::UIElements::TextEditorEventHandler {
        fields {
            pub m_Changed: bool,
            pub m_ShouldInvokeUpdateValue: bool,
        }
        methods {
            inst fn ApplyTextIfNeeded();
            virtual(6) fn HandleEventBubbleUp(evt: __il::Gc<crate::UnityEngine::UIElements::EventBase>);
            ctor fn New(textElement: __il::Gc<crate::UnityEngine::UIElements::TextElement>, editingUtilities: __il::Gc<crate::UnityEngine::TextEditingUtilities>);
            inst fn OnBlur(_cordl__: __il::Gc<crate::UnityEngine::UIElements::BlurEvent>);
            inst fn OnExecuteCommandEvent(evt: __il::Gc<crate::UnityEngine::UIElements::ExecuteCommandEvent>);
            inst fn OnFocus(_cordl__: __il::Gc<crate::UnityEngine::UIElements::FocusEvent>);
            inst fn OnIMEInput(_cordl__: __il::Gc<crate::UnityEngine::UIElements::IMEEvent>);
            inst fn OnKeyDown(evt: __il::Gc<crate::UnityEngine::UIElements::KeyDownEvent>);
            inst fn OnNavigationEvent<TEvent>(evt: __il::Gc<crate::UnityEngine::UIElements::NavigationEventBase_1<TEvent>>);
            inst fn OnValidateCommandEvent(evt: __il::Gc<crate::UnityEngine::UIElements::ValidateCommandEvent>);
            inst fn UpdateLabel(generatePreview: bool);
            inst fn _ctor(textElement: __il::Gc<crate::UnityEngine::UIElements::TextElement>, editingUtilities: __il::Gc<crate::UnityEngine::TextEditingUtilities>) = ".ctor";
        }
    }
}
