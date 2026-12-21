use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+TextEditorEventHandler")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "TextEditorEventHandler", feature = "UnityEngine+UIElements+TextEditorEventHandler")]
    class TextEditorEventHandler: __il::Il2CppObject {
        fields {
            pub textElement: __il::Gc<crate::UnityEngine::UIElements::TextElement>,
            pub editingUtilities: __il::Gc<crate::UnityEngine::TextEditingUtilities>,
        }
        methods {
            virtual(6) fn HandleEventBubbleUp(evt: __il::Gc<crate::UnityEngine::UIElements::EventBase>);
            ctor fn New(textElement: __il::Gc<crate::UnityEngine::UIElements::TextElement>, editingUtilities: __il::Gc<crate::UnityEngine::TextEditingUtilities>);
            virtual(4) fn RegisterCallbacksOnTarget(target: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
            virtual(5) fn UnregisterCallbacksFromTarget(target: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
            inst fn _ctor(textElement: __il::Gc<crate::UnityEngine::UIElements::TextElement>, editingUtilities: __il::Gc<crate::UnityEngine::TextEditingUtilities>) = ".ctor";
        }
    }
}
