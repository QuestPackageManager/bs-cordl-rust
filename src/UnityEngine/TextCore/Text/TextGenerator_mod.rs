use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+TextCore+Text+TextGenerator")]
cordl_type! {
    #[il2cpp("UnityEngine.TextCore.Text", "TextGenerator", feature = "UnityEngine+TextCore+Text+TextGenerator")]
    class TextGenerator: __il::Il2CppObject {
        fields {
            pub m_TextBackingArray: crate::UnityEngine::TextCore::Text::TextBackingContainer,
            pub m_TextProcessingArray: __il::Gc<__il::Il2CppArray<crate::UnityEngine::TextCore::Text::TextProcessingElement>>,
            pub m_InternalTextProcessingArraySize: i32,
            pub m_VertexBufferAutoSizeReduction: bool,
            pub m_HtmlTag: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>,
            pub m_HighlightState: crate::UnityEngine::TextCore::Text::HighlightState,
            pub m_IsIgnoringAlignment: bool,
            pub m_IsTextTruncated: bool,
            pub m_RectTransformCorners: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector3>>,
            pub m_MarginWidth: f32,
            pub m_MarginHeight: f32,
            pub m_PreferredWidth: f32,
            pub m_PreferredHeight: f32,
            pub m_CurrentFontAsset: __il::Gc<crate::UnityEngine::TextCore::Text::FontAsset>,
            pub m_CurrentMaterial: __il::Gc<crate::UnityEngine::Material>,
            pub m_CurrentMaterialIndex: i32,
            pub m_MaterialReferenceStack: crate::UnityEngine::TextCore::Text::TextProcessingStack_1<crate::UnityEngine::TextCore::Text::MaterialReference>,
            pub m_Padding: f32,
            pub m_CurrentSpriteAsset: __il::Gc<crate::UnityEngine::TextCore::Text::SpriteAsset>,
            pub m_TotalCharacterCount: i32,
            pub m_FontSize: f32,
            pub m_FontScaleMultiplier: f32,
            pub m_ShouldRenderBitmap: bool,
            pub m_CurrentFontSize: f32,
            pub m_SizeStack: crate::UnityEngine::TextCore::Text::TextProcessingStack_1<f32>,
            pub m_TextStyleStacks: __il::Gc<__il::Il2CppArray<crate::UnityEngine::TextCore::Text::TextProcessingStack_1<i32>>>,
            pub m_TextStyleStackDepth: i32,
            pub m_FontStyleInternal: crate::UnityEngine::TextCore::Text::FontStyles,
            pub m_FontStyleStack: crate::UnityEngine::TextCore::Text::FontStyleStack,
            pub m_FontWeightInternal: crate::UnityEngine::TextCore::Text::TextFontWeight,
            pub m_FontWeightStack: crate::UnityEngine::TextCore::Text::TextProcessingStack_1<crate::UnityEngine::TextCore::Text::TextFontWeight>,
            pub m_LineJustification: crate::UnityEngine::TextCore::Text::TextAlignment,
            pub m_LineJustificationStack: crate::UnityEngine::TextCore::Text::TextProcessingStack_1<crate::UnityEngine::TextCore::Text::TextAlignment>,
            pub _m_BaselineOffset: f32,
            pub m_BaselineOffsetStack: crate::UnityEngine::TextCore::Text::TextProcessingStack_1<f32>,
            pub m_FontColor32: crate::UnityEngine::Color32,
            pub m_HtmlColor: crate::UnityEngine::Color32,
            pub m_UnderlineColor: crate::UnityEngine::Color32,
            pub m_StrikethroughColor: crate::UnityEngine::Color32,
            pub m_ColorStack: crate::UnityEngine::TextCore::Text::TextProcessingStack_1<crate::UnityEngine::Color32>,
            pub m_UnderlineColorStack: crate::UnityEngine::TextCore::Text::TextProcessingStack_1<crate::UnityEngine::Color32>,
            pub m_StrikethroughColorStack: crate::UnityEngine::TextCore::Text::TextProcessingStack_1<crate::UnityEngine::Color32>,
            pub m_HighlightColorStack: crate::UnityEngine::TextCore::Text::TextProcessingStack_1<crate::UnityEngine::Color32>,
            pub m_HighlightStateStack: crate::UnityEngine::TextCore::Text::TextProcessingStack_1<crate::UnityEngine::TextCore::Text::HighlightState>,
            pub m_ItalicAngleStack: crate::UnityEngine::TextCore::Text::TextProcessingStack_1<i32>,
            pub m_ColorGradientPreset: __il::Gc<crate::UnityEngine::TextCore::Text::TextColorGradient>,
            pub m_ColorGradientStack: crate::UnityEngine::TextCore::Text::TextProcessingStack_1<__il::Gc<crate::UnityEngine::TextCore::Text::TextColorGradient>>,
            pub m_ColorGradientPresetIsTinted: bool,
            pub m_ActionStack: crate::UnityEngine::TextCore::Text::TextProcessingStack_1<i32>,
            pub _m_LineOffset: f32,
            pub _m_LineHeight: f32,
            pub m_IsDrivenLineSpacing: bool,
            pub m_CSpacing: f32,
            pub m_MonoSpacing: f32,
            pub m_DuoSpace: bool,
            pub _m_XAdvance: f32,
            pub m_TagLineIndent: f32,
            pub m_TagIndent: f32,
            pub m_IndentStack: crate::UnityEngine::TextCore::Text::TextProcessingStack_1<f32>,
            pub m_TagNoParsing: bool,
            pub m_CharacterCount: i32,
            pub m_FirstCharacterOfLine: i32,
            pub m_LastCharacterOfLine: i32,
            pub m_FirstVisibleCharacterOfLine: i32,
            pub m_LastVisibleCharacterOfLine: i32,
            pub m_MaxLineAscender: f32,
            pub m_MaxLineDescender: f32,
            pub m_LineNumber: i32,
            pub m_LineVisibleCharacterCount: i32,
            pub m_LineVisibleSpaceCount: i32,
            pub m_FirstOverflowCharacterIndex: i32,
            pub m_MarginLeft: f32,
            pub m_MarginRight: f32,
            pub m_Width: f32,
            pub m_MeshExtents: crate::UnityEngine::TextCore::Text::Extents,
            pub m_MaxCapHeight: f32,
            pub m_MaxAscender: f32,
            pub m_MaxDescender: f32,
            pub m_IsNonBreakingSpace: bool,
            pub m_SavedWordWrapState: crate::UnityEngine::TextCore::Text::WordWrapState,
            pub m_SavedLineState: crate::UnityEngine::TextCore::Text::WordWrapState,
            pub m_SavedEllipsisState: crate::UnityEngine::TextCore::Text::WordWrapState,
            pub m_SavedLastValidState: crate::UnityEngine::TextCore::Text::WordWrapState,
            pub m_SavedSoftLineBreakState: crate::UnityEngine::TextCore::Text::WordWrapState,
            pub m_TextElementType: crate::UnityEngine::TextCore::Text::TextElementType,
            pub m_isTextLayoutPhase: bool,
            pub m_SpriteIndex: i32,
            pub m_SpriteColor: crate::UnityEngine::Color32,
            pub m_CachedTextElement: __il::Gc<crate::UnityEngine::TextCore::Text::TextElement>,
            pub m_HighlightColor: crate::UnityEngine::Color32,
            pub m_CharWidthAdjDelta: f32,
            pub m_MaxFontSize: f32,
            pub m_MinFontSize: f32,
            pub m_AutoSizeIterationCount: i32,
            pub m_AutoSizeMaxIterationCount: i32,
            pub m_StartOfLineAscender: f32,
            pub m_LineSpacingDelta: f32,
            pub m_MaterialReferences: __il::Gc<__il::Il2CppArray<crate::UnityEngine::TextCore::Text::MaterialReference>>,
            pub m_SpriteCount: i32,
            pub m_StyleStack: crate::UnityEngine::TextCore::Text::TextProcessingStack_1<i32>,
            pub m_EllipsisInsertionCandidateStack: crate::UnityEngine::TextCore::Text::TextProcessingStack_1<crate::UnityEngine::TextCore::Text::WordWrapState>,
            pub m_SpriteAnimationId: i32,
            pub m_ItalicAngle: i32,
            pub m_FXScale: crate::UnityEngine::Vector3,
            pub m_FXRotation: crate::UnityEngine::Quaternion,
            pub m_LastBaseGlyphIndex: i32,
            pub m_PageAscender: f32,
            pub m_XmlAttribute: __il::Gc<__il::Il2CppArray<crate::UnityEngine::TextCore::Text::RichTextTagAttribute>>,
            pub m_AttributeParameterValues: __il::Gc<__il::Il2CppArray<f32>>,
            pub m_MaterialReferenceIndexLookup: __il::Gc<crate::System::Collections::Generic::Dictionary_2<i32, i32>>,
            pub m_IsCalculatingPreferredValues: bool,
            pub m_TintSprite: bool,
            pub m_Ellipsis: crate::UnityEngine::TextCore::Text::TextGenerator_SpecialCharacter,
            pub m_Underline: crate::UnityEngine::TextCore::Text::TextGenerator_SpecialCharacter,
            pub m_InternalTextElementInfo: __il::Gc<__il::Il2CppArray<crate::UnityEngine::TextCore::Text::TextElementInfo>>,
        }
        consts {
            k_CarriageReturn: i32 = 13i32;
            k_CjkEnd: i32 = 40959i32;
            k_CjkFormsEnd: i32 = 65103i32;
            k_CjkFormsStart: i32 = 65072i32;
            k_CjkHalfwidthEnd: i32 = 65519i32;
            k_CjkHalfwidthStart: i32 = 65280i32;
            k_CjkIdeographsEnd: i32 = 64255i32;
            k_CjkIdeographsStart: i32 = 63744i32;
            k_CjkStart: i32 = 11904i32;
            k_DoubleQuotes: i32 = 34i32;
            k_EndOfText: i32 = 3i32;
            k_Equal: i32 = 61i32;
            k_FigureSpace: i32 = 8199i32;
            k_FloatUnset: f32 = -32767f32;
            k_GreaterThan: i32 = 62i32;
            k_HangulJameExtendedEnd: i32 = 43391i32;
            k_HangulJameExtendedStart: i32 = 43360i32;
            k_HangulJamoEnd: i32 = 4607i32;
            k_HangulJamoStart: i32 = 4352i32;
            k_HangulSyllablesEnd: i32 = 55295i32;
            k_HangulSyllablesStart: i32 = 44032i32;
            k_HorizontalEllipsis: i32 = 8230i32;
            k_Hyphen: i32 = 8208i32;
            k_HyphenMinus: i32 = 45i32;
            k_LesserThan: i32 = 60i32;
            k_LineFeed: i32 = 10i32;
            k_LineSeparator: i32 = 8232i32;
            k_MaxCharacters: i32 = 8i32;
            k_NarrowNoBreakSpace: i32 = 8239i32;
            k_NoBreakSpace: i32 = 160i32;
            k_NonBreakingHyphen: i32 = 8209i32;
            k_NumberSign: i32 = 35i32;
            k_ParagraphSeparator: i32 = 8233i32;
            k_PercentSign: i32 = 37i32;
            k_Period: i32 = 46i32;
            k_Plus: i32 = 43i32;
            k_RightSingleQuote: i32 = 8217i32;
            k_SingleQuote: i32 = 39i32;
            k_SoftHyphen: i32 = 173i32;
            k_Space: i32 = 32i32;
            k_Square: i32 = 9633i32;
            k_Tab: i32 = 9i32;
            k_Underline: i32 = 95i32;
            k_VerticalTab: i32 = 11i32;
            k_WordJoiner: i32 = 8288i32;
            k_ZeroWidthSpace: i32 = 8203i32;
        }
        types {
            #[cfg(feature = "UnityEngine+TextCore+Text+TextGenerator+MissingCharacterEventCallback")]
            pub MissingCharacterEventCallback = crate::UnityEngine::TextCore::Text::TextGenerator_MissingCharacterEventCallback;
            #[cfg(feature = "UnityEngine+TextCore+Text+TextGenerator+SpecialCharacter")]
            pub SpecialCharacter = crate::UnityEngine::TextCore::Text::TextGenerator_SpecialCharacter;
        }
        methods {
            virtual(4) fn CalculatePreferredValues(fontSize: __il::ByRefMut<f32>, marginSize: crate::UnityEngine::Vector2, isTextAutoSizingEnabled: bool, generationSettings: __il::Gc<crate::UnityEngine::TextCore::Text::TextGenerationSettings>, textInfo: __il::Gc<crate::UnityEngine::TextCore::Text::TextInfo>) -> crate::UnityEngine::Vector2;
            inst fn ClearMarkupTagAttributes();
            static fn ClearMesh(updateMesh: bool, textInfo: __il::Gc<crate::UnityEngine::TextCore::Text::TextInfo>);
            inst fn CloseAllLinkTags(textInfo: __il::Gc<crate::UnityEngine::TextCore::Text::TextInfo>);
            inst fn CloseLastLinkTag(textInfo: __il::Gc<crate::UnityEngine::TextCore::Text::TextInfo>);
            inst fn CloseLinkTag(textInfo: __il::Gc<crate::UnityEngine::TextCore::Text::TextInfo>, index: i32);
            inst fn ComputeMarginSize(rect: crate::UnityEngine::Rect, margins: crate::UnityEngine::Vector4);
            inst fn DoMissingGlyphCallback(unicode: u32, stringIndex: i32, fontAsset: __il::Gc<crate::UnityEngine::TextCore::Text::FontAsset>, textInfo: __il::Gc<crate::UnityEngine::TextCore::Text::TextInfo>);
            inst fn DrawTextHighlight(start: crate::UnityEngine::Vector3, end: crate::UnityEngine::Vector3, highlightColor: crate::UnityEngine::Color32, generationSettings: __il::Gc<crate::UnityEngine::TextCore::Text::TextGenerationSettings>, textInfo: __il::Gc<crate::UnityEngine::TextCore::Text::TextInfo>);
            inst fn DrawUnderlineMesh(start: crate::UnityEngine::Vector3, end: crate::UnityEngine::Vector3, startScale: f32, endScale: f32, maxScale: f32, sdfScale: f32, underlineColor: crate::UnityEngine::Color32, generationSettings: __il::Gc<crate::UnityEngine::TextCore::Text::TextGenerationSettings>, textInfo: __il::Gc<crate::UnityEngine::TextCore::Text::TextInfo>);
            inst fn EnsureMeshInfoCapacityForMaterialReferences(textInfo: __il::Gc<crate::UnityEngine::TextCore::Text::TextInfo>, generationSettings: __il::Gc<crate::UnityEngine::TextCore::Text::TextGenerationSettings>);
            inst fn GenerateText(settings: __il::Gc<crate::UnityEngine::TextCore::Text::TextGenerationSettings>, textInfo: __il::Gc<crate::UnityEngine::TextCore::Text::TextInfo>);
            inst fn GenerateTextMesh(generationSettings: __il::Gc<crate::UnityEngine::TextCore::Text::TextGenerationSettings>, textInfo: __il::Gc<crate::UnityEngine::TextCore::Text::TextInfo>);
            inst fn GetEllipsisSpecialCharacter(generationSettings: __il::Gc<crate::UnityEngine::TextCore::Text::TextGenerationSettings>) -> bool;
            inst fn GetPreferredValues(settings: __il::Gc<crate::UnityEngine::TextCore::Text::TextGenerationSettings>, textInfo: __il::Gc<crate::UnityEngine::TextCore::Text::TextInfo>) -> crate::UnityEngine::Vector2;
            inst fn GetPreferredValuesInternal(generationSettings: __il::Gc<crate::UnityEngine::TextCore::Text::TextGenerationSettings>, textInfo: __il::Gc<crate::UnityEngine::TextCore::Text::TextInfo>) -> crate::UnityEngine::Vector2;
            inst fn GetSpecialCharacters(generationSettings: __il::Gc<crate::UnityEngine::TextCore::Text::TextGenerationSettings>) -> bool;
            static fn GetSpriteCharacterFromSpriteAssetThreadSafe(unicode: u32, spriteAsset: __il::Gc<crate::UnityEngine::TextCore::Text::SpriteAsset>) -> __il::Gc<crate::UnityEngine::TextCore::Text::SpriteCharacter>;
            static fn GetSpriteFromFallbacksThreadSafe(unicode: u32, fallbacks: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::TextCore::Text::SpriteAsset>>>, searched: __il::Gc<crate::System::Collections::Generic::HashSet_1<i32>>) -> __il::Gc<crate::UnityEngine::TextCore::Text::SpriteCharacter>;
            inst fn GetTextElement(generationSettings: __il::Gc<crate::UnityEngine::TextCore::Text::TextGenerationSettings>, unicode: u32, fontAsset: __il::Gc<crate::UnityEngine::TextCore::Text::FontAsset>, fontStyle: crate::UnityEngine::TextCore::Text::FontStyles, fontWeight: crate::UnityEngine::TextCore::Text::TextFontWeight, isUsingAlternativeTypeface: __il::ByRefMut<bool>, populateLigatures: bool) -> __il::Gc<crate::UnityEngine::TextCore::Text::TextElement>;
            inst fn GetUnderlineSpecialCharacter(generationSettings: __il::Gc<crate::UnityEngine::TextCore::Text::TextGenerationSettings>) -> bool;
            inst fn InsertNewLine(i: i32, baseScale: f32, currentElementScale: f32, currentEmScale: f32, boldSpacingAdjustment: f32, characterSpacingAdjustment: f32, width: f32, lineGap: f32, isMaxVisibleDescenderSet: __il::ByRefMut<bool>, maxVisibleDescender: __il::ByRefMut<f32>, generationSettings: __il::Gc<crate::UnityEngine::TextCore::Text::TextGenerationSettings>, textInfo: __il::Gc<crate::UnityEngine::TextCore::Text::TextInfo>);
            inst fn LayoutPhase(textInfo: __il::Gc<crate::UnityEngine::TextCore::Text::TextInfo>, generationSettings: __il::Gc<crate::UnityEngine::TextCore::Text::TextGenerationSettings>, maxVisibleDescender: f32);
            ctor fn New();
            inst fn ParsingPhase(textInfo: __il::Gc<crate::UnityEngine::TextCore::Text::TextInfo>, generationSettings: __il::Gc<crate::UnityEngine::TextCore::Text::TextGenerationSettings>, charCode: __il::ByRefMut<u32>, maxVisibleDescender: __il::ByRefMut<f32>);
            inst fn PopulateFontAsset(generationSettings: __il::Gc<crate::UnityEngine::TextCore::Text::TextGenerationSettings>, textProcessingArray: __il::Gc<__il::Il2CppArray<crate::UnityEngine::TextCore::Text::TextProcessingElement>>) -> bool;
            inst fn PopulateTextBackingArray(sourceText: __il::ByRef<crate::UnityEngine::TextCore::Text::RenderedText>);
            inst fn PopulateTextProcessingArray(generationSettings: __il::Gc<crate::UnityEngine::TextCore::Text::TextGenerationSettings>);
            inst fn Prepare(generationSettings: __il::Gc<crate::UnityEngine::TextCore::Text::TextGenerationSettings>, textInfo: __il::Gc<crate::UnityEngine::TextCore::Text::TextInfo>);
            inst fn PrepareFontAsset(generationSettings: __il::Gc<crate::UnityEngine::TextCore::Text::TextGenerationSettings>) -> bool;
            inst fn RestoreWordWrappingState(state: __il::ByRefMut<crate::UnityEngine::TextCore::Text::WordWrapState>, textInfo: __il::Gc<crate::UnityEngine::TextCore::Text::TextInfo>) -> i32;
            inst fn Round(v: f32) -> f32;
            inst fn SaveGlyphVertexInfo(padding: f32, stylePadding: f32, vertexColor: crate::UnityEngine::Color32, generationSettings: __il::Gc<crate::UnityEngine::TextCore::Text::TextGenerationSettings>, textInfo: __il::Gc<crate::UnityEngine::TextCore::Text::TextInfo>);
            inst fn SaveSpriteVertexInfo(vertexColor: crate::UnityEngine::Color32, generationSettings: __il::Gc<crate::UnityEngine::TextCore::Text::TextGenerationSettings>, textInfo: __il::Gc<crate::UnityEngine::TextCore::Text::TextInfo>);
            inst fn SaveWordWrappingState(state: __il::ByRefMut<crate::UnityEngine::TextCore::Text::WordWrapState>, index: i32, count: i32, textInfo: __il::Gc<crate::UnityEngine::TextCore::Text::TextInfo>);
            inst fn SetArraySizes(textProcessingArray: __il::Gc<__il::Il2CppArray<crate::UnityEngine::TextCore::Text::TextProcessingElement>>, generationSettings: __il::Gc<crate::UnityEngine::TextCore::Text::TextGenerationSettings>, textInfo: __il::Gc<crate::UnityEngine::TextCore::Text::TextInfo>) -> i32;
            inst fn ValidateHtmlTag(chars: __il::Gc<__il::Il2CppArray<crate::UnityEngine::TextCore::Text::TextProcessingElement>>, startIndex: i32, endIndex: __il::ByRefMut<i32>, generationSettings: __il::Gc<crate::UnityEngine::TextCore::Text::TextGenerationSettings>, textInfo: __il::Gc<crate::UnityEngine::TextCore::Text::TextInfo>, isThreadSuccess: __il::ByRefMut<bool>) -> bool;
            inst fn _ctor() = ".ctor";
            static fn get_IsExecutingJob() -> bool;
            inst fn get_NeedToRound() -> bool;
            inst fn get_isTextTruncated() -> bool;
            inst fn get_m_BaselineOffset() -> f32;
            inst fn get_m_LineHeight() -> f32;
            inst fn get_m_LineOffset() -> f32;
            inst fn get_m_XAdvance() -> f32;
            static fn set_IsExecutingJob(value: bool);
            inst fn set_m_BaselineOffset(value: f32);
            inst fn set_m_LineHeight(value: f32);
            inst fn set_m_LineOffset(value: f32);
            inst fn set_m_XAdvance(value: f32);
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+TextCore+Text+TextGenerator+MissingCharacterEventCallback"
)]
cordl_type! {
    #[il2cpp("UnityEngine.TextCore.Text", "TextGenerator/MissingCharacterEventCallback", feature = "UnityEngine+TextCore+Text+TextGenerator+MissingCharacterEventCallback")]
    class TextGenerator_MissingCharacterEventCallback: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(unicode: u32, stringIndex: i32, text: __il::Gc<crate::UnityEngine::TextCore::Text::TextInfo>, fontAsset: __il::Gc<crate::UnityEngine::TextCore::Text::FontAsset>);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+TextCore+Text+TextGenerator+SpecialCharacter")]
cordl_type! {
    #[il2cpp("UnityEngine.TextCore.Text", "TextGenerator/SpecialCharacter", feature = "UnityEngine+TextCore+Text+TextGenerator+SpecialCharacter")]
    struct TextGenerator_SpecialCharacter {
        fields {
            pub character: __il::Gc<crate::UnityEngine::TextCore::Text::Character>,
            pub fontAsset: __il::Gc<crate::UnityEngine::TextCore::Text::FontAsset>,
            pub material: __il::Gc<crate::UnityEngine::Material>,
            pub materialIndex: i32,
        }
        methods {
            inst fn _ctor(character: __il::Gc<crate::UnityEngine::TextCore::Text::Character>, materialIndex: i32) = ".ctor";
        }
    }
}
