use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+TextCore+Text+TextGeneratorUtilities")]
cordl_type! {
    #[il2cpp("UnityEngine.TextCore.Text", "TextGeneratorUtilities", feature = "UnityEngine+TextCore+Text+TextGeneratorUtilities")]
    class TextGeneratorUtilities: __il::Il2CppObject {
        methods {
            static fn AdjustLineOffset(startIndex: i32, endIndex: i32, offset: f32, textInfo: __il::Gc<crate::UnityEngine::TextCore::Text::TextInfo>);
            static fn Approximately(a: f32, b: f32) -> bool;
            static fn ConvertToFloat_ByRefMut1(chars: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, startIndex: i32, length: i32, lastIndex: __il::ByRefMut<i32>) -> f32 = "ConvertToFloat";
            static fn ConvertToFloat_Il2CppArray_i32_i32_0(chars: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, startIndex: i32, length: i32) -> f32 = "ConvertToFloat";
            static fn ConvertToUTF32(highSurrogate: u32, lowSurrogate: u32) -> u32;
            static fn FillCharacterVertexBuffers(i: i32, convertToLinearSpace: bool, generationSettings: __il::Gc<crate::UnityEngine::TextCore::Text::TextGenerationSettings>, textInfo: __il::Gc<crate::UnityEngine::TextCore::Text::TextInfo>, needToRound: bool);
            static fn FillSpriteVertexBuffers(i: i32, convertToLinearSpace: bool, generationSettings: __il::Gc<crate::UnityEngine::TextCore::Text::TextGenerationSettings>, textInfo: __il::Gc<crate::UnityEngine::TextCore::Text::TextInfo>);
            static fn GammaToLinear_Color32_0(c: crate::UnityEngine::Color32) -> crate::UnityEngine::Color32 = "GammaToLinear";
            static fn GammaToLinear_u8_1(value: u8) -> u8 = "GammaToLinear";
            static fn GetAttributeParameters(chars: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, startIndex: i32, length: i32, parameters: __il::ByRefMut<__il::Gc<__il::Il2CppArray<f32>>>) -> i32;
            static fn GetHorizontalAlignment(anchor: crate::UnityEngine::TextAnchor) -> crate::UnityEngine::TextCore::HorizontalAlignment;
            static fn GetMarkupTagHashCode_Il2CppArray1(styleDefinition: __il::Gc<__il::Il2CppArray<u32>>, readIndex: i32) -> i32 = "GetMarkupTagHashCode";
            static fn GetMarkupTagHashCode_TextBackingContainer0(styleDefinition: crate::UnityEngine::TextCore::Text::TextBackingContainer, readIndex: i32) -> i32 = "GetMarkupTagHashCode";
            static fn GetStyle(generationSetting: __il::Gc<crate::UnityEngine::TextCore::Text::TextGenerationSettings>, hashCode: i32) -> __il::Gc<crate::UnityEngine::TextCore::Text::TextStyle>;
            static fn GetStyleHashCode_ByRefMut_i32_ByRefMut0(text: __il::ByRefMut<__il::Gc<__il::Il2CppArray<u32>>>, index: i32, closeIndex: __il::ByRefMut<i32>) -> i32 = "GetStyleHashCode";
            static fn GetStyleHashCode_ByRefMut_i32_ByRefMut1(text: __il::ByRefMut<crate::UnityEngine::TextCore::Text::TextBackingContainer>, index: i32, closeIndex: __il::ByRefMut<i32>) -> i32 = "GetStyleHashCode";
            static fn GetUTF16_Il2CppArray0(text: __il::Gc<__il::Il2CppArray<u32>>, i: i32) -> u32 = "GetUTF16";
            static fn GetUTF16_TextBackingContainer1(text: crate::UnityEngine::TextCore::Text::TextBackingContainer, i: i32) -> u32 = "GetUTF16";
            static fn GetUTF32_Il2CppArray0(text: __il::Gc<__il::Il2CppArray<u32>>, i: i32) -> u32 = "GetUTF32";
            static fn GetUTF32_TextBackingContainer1(text: crate::UnityEngine::TextCore::Text::TextBackingContainer, i: i32) -> u32 = "GetUTF32";
            static fn GetVerticalAlignment(anchor: crate::UnityEngine::TextAnchor) -> crate::UnityEngine::TextCore::VerticalAlignment;
            static fn HexCharsToColor(hexChars: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, startIndex: i32, tagCount: i32) -> crate::UnityEngine::Color32;
            static fn HexToInt(hex: __il::Il2CppChar) -> u32;
            static fn InsertClosingStyleTag(charBuffer: __il::ByRefMut<__il::Gc<__il::Il2CppArray<crate::UnityEngine::TextCore::Text::TextProcessingElement>>>, writeIndex: __il::ByRefMut<i32>, textStyleStackDepth: __il::ByRefMut<i32>, textStyleStacks: __il::ByRefMut<__il::Gc<__il::Il2CppArray<crate::UnityEngine::TextCore::Text::TextProcessingStack_1<i32>>>>, generationSettings: __il::ByRefMut<__il::Gc<crate::UnityEngine::TextCore::Text::TextGenerationSettings>>);
            static fn InsertClosingTextStyle(style: __il::Gc<crate::UnityEngine::TextCore::Text::TextStyle>, charBuffer: __il::ByRefMut<__il::Gc<__il::Il2CppArray<crate::UnityEngine::TextCore::Text::TextProcessingElement>>>, writeIndex: __il::ByRefMut<i32>, textStyleStackDepth: __il::ByRefMut<i32>, textStyleStacks: __il::ByRefMut<__il::Gc<__il::Il2CppArray<crate::UnityEngine::TextCore::Text::TextProcessingStack_1<i32>>>>, generationSettings: __il::ByRefMut<__il::Gc<crate::UnityEngine::TextCore::Text::TextGenerationSettings>>);
            static fn InsertOpeningStyleTag(style: __il::Gc<crate::UnityEngine::TextCore::Text::TextStyle>, charBuffer: __il::ByRefMut<__il::Gc<__il::Il2CppArray<crate::UnityEngine::TextCore::Text::TextProcessingElement>>>, writeIndex: __il::ByRefMut<i32>, textStyleStackDepth: __il::ByRefMut<i32>, textStyleStacks: __il::ByRefMut<__il::Gc<__il::Il2CppArray<crate::UnityEngine::TextCore::Text::TextProcessingStack_1<i32>>>>, generationSettings: __il::ByRefMut<__il::Gc<crate::UnityEngine::TextCore::Text::TextGenerationSettings>>);
            static fn InsertOpeningTextStyle(style: __il::Gc<crate::UnityEngine::TextCore::Text::TextStyle>, charBuffer: __il::ByRefMut<__il::Gc<__il::Il2CppArray<crate::UnityEngine::TextCore::Text::TextProcessingElement>>>, writeIndex: __il::ByRefMut<i32>, textStyleStackDepth: __il::ByRefMut<i32>, textStyleStacks: __il::ByRefMut<__il::Gc<__il::Il2CppArray<crate::UnityEngine::TextCore::Text::TextProcessingStack_1<i32>>>>, generationSettings: __il::ByRefMut<__il::Gc<crate::UnityEngine::TextCore::Text::TextGenerationSettings>>);
            static fn InsertTextStyleInTextProcessingArray(charBuffer: __il::ByRefMut<__il::Gc<__il::Il2CppArray<crate::UnityEngine::TextCore::Text::TextProcessingElement>>>, writeIndex: __il::ByRefMut<i32>, styleDefinition: __il::Gc<__il::Il2CppArray<u32>>, textStyleStackDepth: __il::ByRefMut<i32>, textStyleStacks: __il::ByRefMut<__il::Gc<__il::Il2CppArray<crate::UnityEngine::TextCore::Text::TextProcessingStack_1<i32>>>>, generationSettings: __il::ByRefMut<__il::Gc<crate::UnityEngine::TextCore::Text::TextGenerationSettings>>);
            static fn IsBaseGlyph(c: u32) -> bool;
            static fn IsBitmapRendering(glyphRenderMode: crate::UnityEngine::TextCore::LowLevel::GlyphRenderMode) -> bool;
            static fn IsCJK(c: u32) -> bool;
            static fn IsEmoji(c: u32) -> bool;
            static fn IsEmojiPresentationForm(c: u32) -> bool;
            static fn IsHangul(c: u32) -> bool;
            static fn IsValidUTF16(text: crate::UnityEngine::TextCore::Text::TextBackingContainer, index: i32) -> bool;
            static fn IsValidUTF32(text: crate::UnityEngine::TextCore::Text::TextBackingContainer, index: i32) -> bool;
            static fn LegacyAlignmentToNewAlignment(anchor: crate::UnityEngine::TextAnchor) -> crate::UnityEngine::TextCore::Text::TextAlignment;
            static fn LegacyStyleToNewStyle(fontStyle: crate::UnityEngine::FontStyle) -> crate::UnityEngine::TextCore::Text::FontStyles;
            static fn MinAlpha(c1: crate::UnityEngine::Color, c2: crate::UnityEngine::Color) -> crate::UnityEngine::Color;
            static fn ReplaceClosingStyleTag(charBuffer: __il::ByRefMut<__il::Gc<__il::Il2CppArray<crate::UnityEngine::TextCore::Text::TextProcessingElement>>>, writeIndex: __il::ByRefMut<i32>, textStyleStackDepth: __il::ByRefMut<i32>, textStyleStacks: __il::ByRefMut<__il::Gc<__il::Il2CppArray<crate::UnityEngine::TextCore::Text::TextProcessingStack_1<i32>>>>, generationSettings: __il::ByRefMut<__il::Gc<crate::UnityEngine::TextCore::Text::TextGenerationSettings>>);
            static fn ReplaceOpeningStyleTag_ByRefMut_i32_ByRefMut_ByRefMut_ByRefMut_ByRefMut_ByRefMut_ByRefMut0(sourceText: __il::ByRefMut<crate::UnityEngine::TextCore::Text::TextBackingContainer>, srcIndex: i32, srcOffset: __il::ByRefMut<i32>, charBuffer: __il::ByRefMut<__il::Gc<__il::Il2CppArray<crate::UnityEngine::TextCore::Text::TextProcessingElement>>>, writeIndex: __il::ByRefMut<i32>, textStyleStackDepth: __il::ByRefMut<i32>, textStyleStacks: __il::ByRefMut<__il::Gc<__il::Il2CppArray<crate::UnityEngine::TextCore::Text::TextProcessingStack_1<i32>>>>, generationSettings: __il::ByRefMut<__il::Gc<crate::UnityEngine::TextCore::Text::TextGenerationSettings>>) -> bool = "ReplaceOpeningStyleTag";
            static fn ReplaceOpeningStyleTag_ByRefMut_i32_ByRefMut_ByRefMut_ByRefMut_ByRefMut_ByRefMut_ByRefMut1(sourceText: __il::ByRefMut<__il::Gc<__il::Il2CppArray<u32>>>, srcIndex: i32, srcOffset: __il::ByRefMut<i32>, charBuffer: __il::ByRefMut<__il::Gc<__il::Il2CppArray<crate::UnityEngine::TextCore::Text::TextProcessingElement>>>, writeIndex: __il::ByRefMut<i32>, textStyleStackDepth: __il::ByRefMut<i32>, textStyleStacks: __il::ByRefMut<__il::Gc<__il::Il2CppArray<crate::UnityEngine::TextCore::Text::TextProcessingStack_1<i32>>>>, generationSettings: __il::ByRefMut<__il::Gc<crate::UnityEngine::TextCore::Text::TextGenerationSettings>>) -> bool = "ReplaceOpeningStyleTag";
            static fn ResizeInternalArray_ByRefMut0<T>(array: __il::ByRefMut<__il::Gc<__il::Il2CppArray<T>>>) = "ResizeInternalArray";
            static fn ResizeInternalArray_i32_1<T>(array: __il::ByRefMut<__il::Gc<__il::Il2CppArray<T>>>, _cordl_size: i32) = "ResizeInternalArray";
            static fn ResizeLineExtents(_cordl_size: i32, textInfo: __il::Gc<crate::UnityEngine::TextCore::Text::TextInfo>);
            static fn ToUpperASCIIFast_Il2CppChar0(c: __il::Il2CppChar) -> __il::Il2CppChar = "ToUpperASCIIFast";
            static fn ToUpperASCIIFast_u32_1(c: u32) -> u32 = "ToUpperASCIIFast";
            static fn ToUpperFast(c: __il::Il2CppChar) -> __il::Il2CppChar;
        }
    }
}
