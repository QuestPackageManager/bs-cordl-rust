use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+TextEditor")]
cordl_type! {
    #[il2cpp("UnityEngine", "TextEditor", feature = "UnityEngine+TextEditor")]
    class TextEditor: __il::Il2CppObject {
        fields {
            pub m_Content: __il::Gc<crate::UnityEngine::GUIContent>,
            pub m_TextSelecting: __il::Gc<crate::UnityEngine::TextSelectingUtilities>,
            pub m_TextEditing: __il::Gc<crate::UnityEngine::TextEditingUtilities>,
            pub m_TextHandle: __il::Gc<crate::UnityEngine::IMGUITextHandle>,
            pub keyboardOnScreen: __il::Gc<crate::UnityEngine::TouchScreenKeyboard>,
            pub controlID: i32,
            pub style: __il::Gc<crate::UnityEngine::GUIStyle>,
            pub hasHorizontalCursorPos: bool,
            pub isPasswordField: bool,
            pub scrollOffset: crate::UnityEngine::Vector2,
            pub m_TextWithWhitespace: __il::Gc<__il::Il2CppString>,
            pub _position_k__BackingField: crate::UnityEngine::Rect,
            pub graphicalCursorPos: crate::UnityEngine::Vector2,
            pub lastCursorPos: crate::UnityEngine::Vector2,
            pub previousContentSize: crate::UnityEngine::Vector2,
        }
        types {
            #[cfg(feature = "UnityEngine+TextEditor+DblClickSnapping")]
            pub DblClickSnapping = crate::UnityEngine::TextEditor_DblClickSnapping;
        }
        methods {
            ctor fn New();
            inst fn OnContentTextChangedHandle();
            virtual(4) fn OnCursorIndexChange();
            virtual(5) fn OnSelectIndexChange();
            inst fn OnTextChangedHandle();
            inst fn UpdateScrollOffset();
            inst fn UpdateTextHandle();
            inst fn _ctor() = ".ctor";
            inst fn get_position() -> crate::UnityEngine::Rect;
            inst fn get_showCursor() -> bool;
            inst fn get_text() -> __il::Gc<__il::Il2CppString>;
            inst fn get_textWithWhitespace() -> __il::Gc<__il::Il2CppString>;
            inst fn set_text(value: __il::Gc<__il::Il2CppString>);
            inst fn set_textWithWhitespace(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+TextEditor+DblClickSnapping")]
cordl_type! {
    #[il2cpp("UnityEngine", "TextEditor/DblClickSnapping")]
    enum TextEditor_DblClickSnapping: u8 {
        PARAGRAPHS = 1u8,
        WORDS = 0u8,
    }
}
