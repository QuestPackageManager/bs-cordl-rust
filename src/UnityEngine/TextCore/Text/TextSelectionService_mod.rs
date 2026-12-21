use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+TextCore+Text+TextSelectionService")]
cordl_type! {
    #[il2cpp("UnityEngine.TextCore.Text", "TextSelectionService", feature = "UnityEngine+TextCore+Text+TextSelectionService")]
    class TextSelectionService: __il::Il2CppObject {
        methods {
            static fn GetCharacterHeightFromIndex(textGenerationInfo: crate::System::IntPtr, index: i32) -> f32;
            static fn GetCursorLogicalIndexFromPosition(textGenerationInfo: crate::System::IntPtr, position: crate::UnityEngine::Vector2) -> i32;
            static fn GetCursorLogicalIndexFromPosition_Injected(textGenerationInfo: crate::System::IntPtr, position: __il::ByRef<crate::UnityEngine::Vector2>) -> i32;
            static fn GetCursorPositionFromLogicalIndex(textGenerationInfo: crate::System::IntPtr, logicalIndex: i32) -> crate::UnityEngine::Vector2;
            static fn GetCursorPositionFromLogicalIndex_Injected(textGenerationInfo: crate::System::IntPtr, logicalIndex: i32, ret: __il::ByRefMut<crate::UnityEngine::Vector2>);
            static fn GetEndOfPreviousWord(textGenerationInfo: crate::System::IntPtr, currentIndex: i32) -> i32;
            static fn GetFirstCharacterIndexOnLine(textGenerationInfo: crate::System::IntPtr, currentIndex: i32) -> i32;
            static fn GetHighlightRectangles(textGenerationInfo: crate::System::IntPtr, cursorIndex: i32, selectIndex: i32) -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rect>>;
            static fn GetHighlightRectangles_Injected(textGenerationInfo: crate::System::IntPtr, cursorIndex: i32, selectIndex: i32, ret: __il::ByRefMut<crate::UnityEngine::Bindings::BlittableArrayWrapper>);
            static fn GetLastCharacterIndexOnLine(textGenerationInfo: crate::System::IntPtr, currentIndex: i32) -> i32;
            static fn GetLineHeight(textGenerationInfo: crate::System::IntPtr, lineIndex: i32) -> f32;
            static fn GetLineNumber(textGenerationInfo: crate::System::IntPtr, logicalIndex: i32) -> i32;
            static fn GetStartOfNextWord(textGenerationInfo: crate::System::IntPtr, currentIndex: i32) -> i32;
            static fn LineDownCharacterPosition(textGenerationInfo: crate::System::IntPtr, originalPos: i32) -> i32;
            static fn LineUpCharacterPosition(textGenerationInfo: crate::System::IntPtr, originalPos: i32) -> i32;
            static fn NextCodePointIndex(textGenerationInfo: crate::System::IntPtr, currentIndex: i32) -> i32;
            static fn PreviousCodePointIndex(textGenerationInfo: crate::System::IntPtr, currentIndex: i32) -> i32;
            static fn SelectCurrentParagraph(textGenerationInfo: crate::System::IntPtr, cursorIndex: __il::ByRefMut<i32>, selectIndex: __il::ByRefMut<i32>);
            static fn SelectCurrentWord(textGenerationInfo: crate::System::IntPtr, currentIndex: i32, startIndex: __il::ByRefMut<i32>, endIndex: __il::ByRefMut<i32>);
            static fn SelectToEndOfParagraph(textGenerationInfo: crate::System::IntPtr, cursorIndex: __il::ByRefMut<i32>);
            static fn SelectToNextParagraph(textGenerationInfo: crate::System::IntPtr, cursorIndex: __il::ByRefMut<i32>);
            static fn SelectToPreviousParagraph(textGenerationInfo: crate::System::IntPtr, cursorIndex: __il::ByRefMut<i32>);
            static fn SelectToStartOfParagraph(textGenerationInfo: crate::System::IntPtr, cursorIndex: __il::ByRefMut<i32>);
            static fn Substring(textGenerationInfo: crate::System::IntPtr, startIndex: i32, endIndex: i32) -> __il::Gc<__il::Il2CppString>;
            static fn Substring_Injected(textGenerationInfo: crate::System::IntPtr, startIndex: i32, endIndex: i32, ret: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>);
        }
    }
}
