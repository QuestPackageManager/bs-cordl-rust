use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+TextEditingUtilities")]
cordl_type! {
    #[il2cpp("UnityEngine", "TextEditingUtilities", feature = "UnityEngine+TextEditingUtilities")]
    class TextEditingUtilities: __il::Il2CppObject {
        fields {
            pub m_TextSelectingUtility: __il::Gc<crate::UnityEngine::TextSelectingUtilities>,
            pub textHandle: __il::Gc<crate::UnityEngine::TextCore::Text::TextHandle>,
            pub m_CursorIndexSavedState: i32,
            pub isCompositionActive: bool,
            pub m_UpdateImeWindowPosition: bool,
            pub OnTextChanged: __il::Gc<crate::System::Action>,
            pub multiline: bool,
            pub m_Text: __il::Gc<__il::Il2CppString>,
            pub m_HighSurrogate: __il::Il2CppChar,
        }
        types {
            #[cfg(feature = "UnityEngine+TextEditingUtilities+KeyEvent")]
            pub KeyEvent = crate::UnityEngine::TextEditingUtilities_KeyEvent;
        }
        methods {
            inst fn Backspace() -> bool;
            inst fn CanPaste() -> bool;
            inst fn Cut() -> bool;
            inst fn Delete() -> bool;
            inst fn DeleteLineBack() -> bool;
            inst fn DeleteSelection() -> bool;
            inst fn DeleteWordBack() -> bool;
            inst fn DeleteWordForward() -> bool;
            inst fn EnableCursorPreviewState();
            inst fn GeneratePreviewString(richText: bool) -> __il::Gc<__il::Il2CppString>;
            inst fn HandleKeyEvent(key: crate::UnityEngine::KeyCode, modifiers: crate::UnityEngine::EventModifiers) -> bool;
            inst fn Insert(c: __il::Il2CppChar) -> bool;
            ctor fn New(selectingUtilities: __il::Gc<crate::UnityEngine::TextSelectingUtilities>, textHandle: __il::Gc<crate::UnityEngine::TextCore::Text::TextHandle>, text: __il::Gc<__il::Il2CppString>);
            inst fn OnBlur();
            inst fn Paste() -> bool;
            inst fn PerformOperation(operation: crate::UnityEngine::TextEditOp);
            inst fn PhysicalKeyboardCanBeUsed() -> bool;
            static fn ReplaceNewlinesWithSpaces(value: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            inst fn ReplaceSelection(replace: __il::Gc<__il::Il2CppString>);
            inst fn RestoreCursorState();
            inst fn SetImeWindowPosition(worldPosition: crate::UnityEngine::Vector2);
            inst fn SetTextWithoutNotify(value: __il::Gc<__il::Il2CppString>);
            inst fn ShouldUpdateImeWindowPosition() -> bool;
            static fn TextEditOpFromEnum(key: crate::UnityEngine::KeyCode, modifiers: crate::UnityEngine::EventModifiers, IsMacOsFamily: bool) -> crate::System::Nullable_1<crate::UnityEngine::TextEditOp>;
            inst fn TouchScreenKeyboardCanBeUsed() -> bool;
            inst fn UpdateImeState() -> bool;
            inst fn _ctor(selectingUtilities: __il::Gc<crate::UnityEngine::TextSelectingUtilities>, textHandle: __il::Gc<crate::UnityEngine::TextCore::Text::TextHandle>, text: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_cursorIndex() -> i32;
            inst fn get_cursorIndexNoValidation() -> i32;
            inst fn get_hasSelection() -> bool;
            inst fn get_selectIndex() -> i32;
            inst fn get_stringCursorIndex() -> i32;
            inst fn get_stringSelectIndex() -> i32;
            inst fn get_text() -> __il::Gc<__il::Il2CppString>;
            inst fn set_cursorIndex(value: i32);
            inst fn set_cursorIndexNoValidation(value: i32);
            inst fn set_revealCursor(value: bool);
            inst fn set_selectIndex(value: i32);
            inst fn set_selectIndexNoValidation(value: i32);
            inst fn set_text(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+TextEditingUtilities+KeyEvent")]
cordl_type! {
    #[il2cpp("UnityEngine", "TextEditingUtilities/KeyEvent", feature = "UnityEngine+TextEditingUtilities+KeyEvent")]
    struct TextEditingUtilities_KeyEvent {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::TextEditingUtilities_KeyEvent>,
        }
        fields {
            pub _key_k__BackingField: crate::UnityEngine::KeyCode,
            pub _modifiers_k__BackingField: crate::UnityEngine::EventModifiers,
        }
        methods {
            virtual(0) fn Equals_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_TextEditingUtilities_KeyEvent1(other: crate::UnityEngine::TextEditingUtilities_KeyEvent) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            inst fn PrintMembers(builder: __il::Gc<crate::System::Text::StringBuilder>) -> bool;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(key: crate::UnityEngine::KeyCode, modifiers: crate::UnityEngine::EventModifiers) = ".ctor";
            inst fn get_key() -> crate::UnityEngine::KeyCode;
            inst fn get_modifiers() -> crate::UnityEngine::EventModifiers;
            static fn op_Equality(left: crate::UnityEngine::TextEditingUtilities_KeyEvent, right: crate::UnityEngine::TextEditingUtilities_KeyEvent) -> bool;
        }
    }
}
