use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+ITextSelection")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "ITextSelection", feature = "UnityEngine+UIElements+ITextSelection")]
    interface ITextSelection {
        methods {
            virtual(14) fn HasSelection() -> bool;
            virtual(15) fn SelectAll();
            virtual(16) fn SelectNone();
            virtual(2) fn get_cursorColor() -> crate::UnityEngine::Color;
            virtual(6) fn get_cursorIndex() -> i32;
            virtual(21) fn get_cursorPosition() -> crate::UnityEngine::Vector2;
            virtual(23) fn get_cursorWidth() -> f32;
            virtual(8) fn get_doubleClickSelectsWord() -> bool;
            virtual(0) fn get_isSelectable() -> bool;
            virtual(22) fn get_lineHeightAtCursorPosition() -> f32;
            virtual(17) fn get_selectAllOnFocus() -> bool;
            virtual(19) fn get_selectAllOnMouseUp() -> bool;
            virtual(10) fn get_selectIndex() -> i32;
            virtual(4) fn get_selectionColor() -> crate::UnityEngine::Color;
            virtual(12) fn get_tripleClickSelectsLine() -> bool;
            virtual(3) fn set_cursorColor(value: crate::UnityEngine::Color);
            virtual(7) fn set_cursorIndex(value: i32);
            virtual(9) fn set_doubleClickSelectsWord(value: bool);
            virtual(1) fn set_isSelectable(value: bool);
            virtual(18) fn set_selectAllOnFocus(value: bool);
            virtual(20) fn set_selectAllOnMouseUp(value: bool);
            virtual(11) fn set_selectIndex(value: i32);
            virtual(5) fn set_selectionColor(value: crate::UnityEngine::Color);
            virtual(13) fn set_tripleClickSelectsLine(value: bool);
        }
    }
}
