use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+TextCore+Text+TextHandle")]
cordl_type! {
    #[il2cpp("UnityEngine.TextCore.Text", "TextHandle", feature = "UnityEngine+TextCore+Text+TextHandle")]
    class TextHandle: __il::Il2CppObject {
        fields {
            pub nativeSettings: crate::UnityEngine::TextCore::NativeTextGenerationSettings,
            pub _preferredSize_k__BackingField: crate::UnityEngine::Vector2,
            pub m_ScreenRect: crate::UnityEngine::Rect,
            pub m_LineHeightDefault: f32,
            pub m_IsPlaceholder: bool,
            pub m_IsEllided: bool,
            pub textGenerationInfo: crate::System::IntPtr,
            pub _TextInfoNode_k__BackingField: __il::Gc<crate::System::Collections::Generic::LinkedListNode_1<__il::Gc<crate::UnityEngine::TextCore::Text::TextInfo>>>,
            pub _IsCachedPermanent_k__BackingField: bool,
            pub _IsCachedTemporary_k__BackingField: bool,
            pub m_PreviousGenerationSettingsHash: i32,
            pub isDirty: bool,
        }
        methods {
            virtual(4) fn AddTextInfoToPermanentCache();
            inst fn AddTextInfoToTemporaryCache(hashCode: i32);
            static fn ConvertPixelUnitsToTextCoreRelativeUnits(fontSize: f32, fontAsset: __il::Gc<crate::UnityEngine::TextCore::Text::FontAsset>) -> f32;
            virtual(1) fn Finalize();
            inst fn FindIntersectingLink(position: crate::UnityEngine::Vector3, inverseYAxis: bool) -> i32;
            inst fn GetCharacterHeightFromIndex(index: i32) -> f32;
            inst fn GetCorrespondingStringIndex(index: i32) -> i32;
            inst fn GetCursorIndexFromPosition(position: crate::UnityEngine::Vector2, inverseYAxis: bool) -> i32;
            virtual(6) fn GetCursorPositionFromStringIndexUsingCharacterHeight(index: i32, inverseYAxis: bool) -> crate::UnityEngine::Vector2;
            inst fn GetCursorPositionFromStringIndexUsingLineHeight(index: i32, useXAdvance: bool, inverseYAxis: bool) -> crate::UnityEngine::Vector2;
            inst fn GetEndOfPreviousWord(currentIndex: i32) -> i32;
            inst fn GetFirstCharacterIndexOnLine(currentIndex: i32) -> i32;
            inst fn GetHighlightRectangles(cursorIndex: i32, selectIndex: i32) -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rect>>;
            inst fn GetLastCharacterIndexOnLine(currentIndex: i32) -> i32;
            inst fn GetLineHeight(lineNumber: i32) -> f32;
            static fn GetLineHeightDefault(settings: __il::Gc<crate::UnityEngine::TextCore::Text::TextGenerationSettings>) -> f32;
            inst fn GetLineHeightFromCharacterIndex(index: i32) -> f32;
            inst fn GetLineInfoFromCharacterIndex(index: i32) -> crate::UnityEngine::TextCore::Text::LineInfo;
            inst fn GetLineNumber(index: i32) -> i32;
            inst fn GetStartOfNextWord(currentIndex: i32) -> i32;
            inst fn IndexOf(value: char, startIndex: i32) -> i32;
            static fn InitArray<T>(array: __il::ByRefMut<__il::Gc<__il::Il2CppArray<T>>>, createInstance: __il::Gc<crate::System::Func_1<T>>);
            static fn InitThreadArrays();
            virtual(7) fn IsAdvancedTextEnabledForElement() -> bool;
            inst fn IsDirty(hashCode: i32) -> bool;
            inst fn IsElided() -> bool;
            inst fn LastIndexOf(value: char, startIndex: i32) -> i32;
            inst fn LineDownCharacterPosition(originalLogicalPos: i32) -> i32;
            inst fn LineUpCharacterPosition(originalLogicalPos: i32) -> i32;
            ctor fn New();
            inst fn NextCodePointIndex(currentIndex: i32) -> i32;
            inst fn PrepareFontAsset() -> bool;
            inst fn PreviousCodePointIndex(currentIndex: i32) -> i32;
            inst fn RemoveTextInfoFromPermanentCache();
            inst fn RemoveTextInfoFromTemporaryCache();
            inst fn SelectCurrentParagraph(cursorIndex: __il::ByRefMut<i32>, selectIndex: __il::ByRefMut<i32>);
            inst fn SelectCurrentWord(index: i32, cursorIndex: __il::ByRefMut<i32>, selectIndex: __il::ByRefMut<i32>);
            inst fn SelectToEndOfParagraph(cursorIndex: __il::ByRefMut<i32>);
            inst fn SelectToNextParagraph(cursorIndex: __il::ByRefMut<i32>);
            inst fn SelectToPreviousParagraph(cursorIndex: __il::ByRefMut<i32>);
            inst fn SelectToStartOfParagraph(cursorIndex: __il::ByRefMut<i32>);
            inst fn SetDirty();
            inst fn Substring(startIndex: i32, length: i32) -> __il::Gc<__il::Il2CppString>;
            inst fn Update() -> __il::Gc<crate::UnityEngine::TextCore::Text::TextInfo>;
            static fn UpdateCurrentFrame();
            inst fn UpdatePreferredSize();
            inst fn UpdatePreferredValues(tgs: __il::Gc<crate::UnityEngine::TextCore::Text::TextGenerationSettings>);
            inst fn UpdateWithHash(hashCode: i32) -> __il::Gc<crate::UnityEngine::TextCore::Text::TextInfo>;
            inst fn _ctor() = ".ctor";
            inst fn get_IsCachedPermanent() -> bool;
            inst fn get_IsCachedTemporary() -> bool;
            virtual(5) fn get_IsPlaceholder() -> bool;
            inst fn get_TextInfoNode() -> __il::Gc<crate::System::Collections::Generic::LinkedListNode_1<__il::Gc<crate::UnityEngine::TextCore::Text::TextInfo>>>;
            inst fn get_characterCount() -> i32;
            static fn get_generator() -> __il::Gc<crate::UnityEngine::TextCore::Text::TextGenerator>;
            static fn get_generators() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::TextCore::Text::TextGenerator>>>;
            inst fn get_preferredSize() -> crate::UnityEngine::Vector2;
            static fn get_settings() -> __il::Gc<crate::UnityEngine::TextCore::Text::TextGenerationSettings>;
            static fn get_settingsArray() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::TextCore::Text::TextGenerationSettings>>>;
            inst fn get_textInfo() -> __il::Gc<crate::UnityEngine::TextCore::Text::TextInfo>;
            static fn get_textInfoCommon() -> __il::Gc<crate::UnityEngine::TextCore::Text::TextInfo>;
            static fn get_textInfosCommon() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::TextCore::Text::TextInfo>>>;
            inst fn get_useAdvancedText() -> bool;
            inst fn set_IsCachedPermanent(value: bool);
            inst fn set_IsCachedTemporary(value: bool);
            inst fn set_TextInfoNode(value: __il::Gc<crate::System::Collections::Generic::LinkedListNode_1<__il::Gc<crate::UnityEngine::TextCore::Text::TextInfo>>>);
            inst fn set_preferredSize(value: crate::UnityEngine::Vector2);
        }
    }
}
