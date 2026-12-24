use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+TextSelectingUtilities")]
cordl_type! {
    #[il2cpp("UnityEngine", "TextSelectingUtilities", feature = "UnityEngine+TextSelectingUtilities")]
    class TextSelectingUtilities: __il::Il2CppObject {
        fields {
            pub dblClickSnap: crate::UnityEngine::TextEditor_DblClickSnapping,
            pub iAltCursorPos: i32,
            pub hasHorizontalCursorPos: bool,
            pub m_bJustSelected: bool,
            pub m_MouseDragSelectsWholeWords: bool,
            pub m_DblClickInitPosStart: i32,
            pub m_DblClickInitPosEnd: i32,
            pub textHandle: __il::Gc<crate::UnityEngine::TextCore::Text::TextHandle>,
            pub m_RevealCursor: bool,
            pub m_CursorIndex: i32,
            pub m_SelectIndex: i32,
            pub OnCursorIndexChange: __il::Gc<crate::System::Action>,
            pub OnSelectIndexChange: __il::Gc<crate::System::Action>,
            pub OnRevealCursorChange: __il::Gc<crate::System::Action>,
        }
        consts {
            kMoveDownHeight: i32 = 5i32;
            kNewLineChar: __il::Il2CppChar = __il::Il2CppChar('\n' as u16);
        }
        types {
            #[cfg(feature = "UnityEngine+TextSelectingUtilities+CharacterType")]
            pub CharacterType = crate::UnityEngine::TextSelectingUtilities_CharacterType;
            #[cfg(feature = "UnityEngine+TextSelectingUtilities+Direction")]
            pub Direction = crate::UnityEngine::TextSelectingUtilities_Direction;
        }
        methods {
            inst fn ClampTextIndex(index: i32) -> i32;
            inst fn ClassifyChar(index: i32) -> crate::UnityEngine::TextSelectingUtilities_CharacterType;
            inst fn ClearCursorPos();
            inst fn Copy();
            inst fn DblClickSnap(snapping: crate::UnityEngine::TextEditor_DblClickSnapping);
            inst fn ExpandSelectGraphicalLineEnd();
            inst fn ExpandSelectGraphicalLineStart();
            inst fn FindEndOfClassification(p: i32, dir: crate::UnityEngine::TextSelectingUtilities_Direction) -> i32;
            inst fn FindEndOfPreviousWord(p: i32) -> i32;
            inst fn FindNextSeperator(startPos: i32) -> i32;
            inst fn FindPrevSeperator(startPos: i32) -> i32;
            inst fn FindStartOfNextWord(p: i32) -> i32;
            inst fn GetGraphicalLineEnd(p: i32) -> i32;
            inst fn GetGraphicalLineStart(p: i32) -> i32;
            inst fn HandleKeyEvent(key: crate::UnityEngine::KeyCode, modifiers: crate::UnityEngine::EventModifiers) -> bool;
            inst fn IndexOfEndOfLine(startIndex: i32) -> i32;
            inst fn MouseDragSelectsWholeWords(on: bool);
            inst fn MoveCursorToPosition_Internal(cursorPosition: crate::UnityEngine::Vector2, shift: bool);
            inst fn MoveDown();
            inst fn MoveGraphicalLineEnd();
            inst fn MoveGraphicalLineStart();
            inst fn MoveLeft();
            inst fn MoveLineEnd();
            inst fn MoveLineStart();
            inst fn MoveParagraphBackward();
            inst fn MoveParagraphForward();
            inst fn MoveRight();
            inst fn MoveTextEnd();
            inst fn MoveTextStart();
            inst fn MoveToEndOfPreviousWord();
            inst fn MoveToStartOfNextWord();
            inst fn MoveUp();
            inst fn MoveWordLeft();
            inst fn MoveWordRight();
            ctor fn New(textHandle: __il::Gc<crate::UnityEngine::TextCore::Text::TextHandle>);
            inst fn NextCodePointIndex(index: i32) -> i32;
            inst fn OnFocus(selectAll: bool);
            inst fn PerformOperation(operation: crate::UnityEngine::TextSelectOp) -> bool;
            inst fn PreviousCodePointIndex(index: i32) -> i32;
            inst fn SelectAll();
            inst fn SelectCurrentParagraph();
            inst fn SelectCurrentWord();
            inst fn SelectDown();
            inst fn SelectGraphicalLineEnd();
            inst fn SelectGraphicalLineStart();
            inst fn SelectLeft();
            inst fn SelectNone();
            inst fn SelectParagraphBackward();
            inst fn SelectParagraphForward();
            inst fn SelectRight();
            inst fn SelectTextEnd();
            inst fn SelectTextStart();
            inst fn SelectToEndOfPreviousWord();
            inst fn SelectToPosition(cursorPosition: crate::UnityEngine::Vector2);
            inst fn SelectToStartOfNextWord();
            inst fn SelectUp();
            inst fn SelectWordLeft();
            inst fn SelectWordRight();
            inst fn SetCursorIndexWithoutNotify(index: i32);
            inst fn SetSelectIndexWithoutNotify(index: i32);
            static fn TextSelectOpFromEnum(key: crate::UnityEngine::KeyCode, modifiers: crate::UnityEngine::EventModifiers, IsMacOsFamily: bool) -> crate::System::Nullable_1<crate::UnityEngine::TextSelectOp>;
            inst fn _ctor(textHandle: __il::Gc<crate::UnityEngine::TextCore::Text::TextHandle>) = ".ctor";
            inst fn get_characterCount() -> i32;
            inst fn get_cursorIndex() -> i32;
            inst fn get_cursorIndexNoValidation() -> i32;
            inst fn get_hasSelection() -> bool;
            inst fn get_m_CharacterCount() -> i32;
            inst fn get_m_TextElementInfos() -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::TextCore::Text::TextElementInfo>>;
            inst fn get_revealCursor() -> bool;
            inst fn get_selectIndex() -> i32;
            inst fn get_selectedText() -> __il::Gc<__il::Il2CppString>;
            inst fn set_cursorIndex(value: i32);
            inst fn set_cursorIndexNoValidation(value: i32);
            inst fn set_revealCursor(value: bool);
            inst fn set_selectIndex(value: i32);
            inst fn set_selectIndexNoValidation(value: i32);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+TextSelectingUtilities+CharacterType")]
cordl_type! {
    #[il2cpp("UnityEngine", "TextSelectingUtilities/CharacterType")]
    enum TextSelectingUtilities_CharacterType: i32 {
        LetterLike = 0i32,
        NewLine = 4i32,
        Symbol = 1i32,
        Symbol2 = 2i32,
        WhiteSpace = 3i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+TextSelectingUtilities+Direction")]
cordl_type! {
    #[il2cpp("UnityEngine", "TextSelectingUtilities/Direction")]
    enum TextSelectingUtilities_Direction: i32 {
        Backward = 1i32,
        Forward = 0i32,
    }
}
