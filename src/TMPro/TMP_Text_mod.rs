use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TMPro+TMP_Text")]
cordl_type! {
    #[il2cpp("TMPro", "TMP_Text", feature = "TMPro+TMP_Text")]
    class TMP_Text: crate::UnityEngine::UI::MaskableGraphic, contract = TMP_Text_Methods, marker = UnityObject {
        fields {
            pub m_text: __il::Gc<__il::Il2CppString>,
            pub m_IsTextBackingStringDirty: bool,
            pub m_TextPreprocessor: __il::Gc<crate::TMPro::ITextPreprocessor>,
            pub m_isRightToLeft: bool,
            pub m_fontAsset: __il::Gc<crate::TMPro::TMP_FontAsset>,
            pub m_currentFontAsset: __il::Gc<crate::TMPro::TMP_FontAsset>,
            pub m_isSDFShader: bool,
            pub m_sharedMaterial: __il::Gc<crate::UnityEngine::Material>,
            pub m_currentMaterial: __il::Gc<crate::UnityEngine::Material>,
            pub m_currentMaterialIndex: i32,
            pub m_fontSharedMaterials: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Material>>>,
            pub m_fontMaterial: __il::Gc<crate::UnityEngine::Material>,
            pub m_fontMaterials: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Material>>>,
            pub m_isMaterialDirty: bool,
            pub m_fontColor32: crate::UnityEngine::Color32,
            pub m_fontColor: crate::UnityEngine::Color,
            pub m_underlineColor: crate::UnityEngine::Color32,
            pub m_strikethroughColor: crate::UnityEngine::Color32,
            pub m_HighlightState: crate::TMPro::HighlightState,
            pub m_ConvertToLinearSpace: bool,
            pub m_enableVertexGradient: bool,
            pub m_colorMode: crate::TMPro::ColorMode,
            pub m_fontColorGradient: crate::TMPro::VertexGradient,
            pub m_fontColorGradientPreset: __il::Gc<crate::TMPro::TMP_ColorGradient>,
            pub m_spriteAsset: __il::Gc<crate::TMPro::TMP_SpriteAsset>,
            pub m_tintAllSprites: bool,
            pub m_tintSprite: bool,
            pub m_spriteColor: crate::UnityEngine::Color32,
            pub m_StyleSheet: __il::Gc<crate::TMPro::TMP_StyleSheet>,
            pub m_TextStyle: __il::Gc<crate::TMPro::TMP_Style>,
            pub m_TextStyleHashCode: i32,
            pub m_overrideHtmlColors: bool,
            pub m_faceColor: crate::UnityEngine::Color32,
            pub m_outlineColor: crate::UnityEngine::Color32,
            pub m_outlineWidth: f32,
            pub m_currentEnvMapRotation: crate::UnityEngine::Vector3,
            pub m_hasEnvMapProperty: bool,
            pub m_fontSize: f32,
            pub m_currentFontSize: f32,
            pub m_fontSizeBase: f32,
            pub m_sizeStack: crate::TMPro::TMP_TextProcessingStack_1<f32>,
            pub m_fontWeight: crate::TMPro::FontWeight,
            pub m_FontWeightInternal: crate::TMPro::FontWeight,
            pub m_FontWeightStack: crate::TMPro::TMP_TextProcessingStack_1<crate::TMPro::FontWeight>,
            pub m_enableAutoSizing: bool,
            pub m_maxFontSize: f32,
            pub m_minFontSize: f32,
            pub m_AutoSizeIterationCount: i32,
            pub m_AutoSizeMaxIterationCount: i32,
            pub m_IsAutoSizePointSizeSet: bool,
            pub m_fontSizeMin: f32,
            pub m_fontSizeMax: f32,
            pub m_fontStyle: crate::TMPro::FontStyles,
            pub m_FontStyleInternal: crate::TMPro::FontStyles,
            pub m_fontStyleStack: crate::TMPro::TMP_FontStyleStack,
            pub m_isUsingBold: bool,
            pub m_HorizontalAlignment: crate::TMPro::HorizontalAlignmentOptions,
            pub m_VerticalAlignment: crate::TMPro::VerticalAlignmentOptions,
            pub m_textAlignment: crate::TMPro::TextAlignmentOptions,
            pub m_lineJustification: crate::TMPro::HorizontalAlignmentOptions,
            pub m_lineJustificationStack: crate::TMPro::TMP_TextProcessingStack_1<crate::TMPro::HorizontalAlignmentOptions>,
            pub m_textContainerLocalCorners: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector3>>,
            pub m_characterSpacing: f32,
            pub m_cSpacing: f32,
            pub m_monoSpacing: f32,
            pub m_duoSpace: bool,
            pub m_characterHorizontalScale: f32,
            pub m_wordSpacing: f32,
            pub m_lineSpacing: f32,
            pub m_lineSpacingDelta: f32,
            pub m_lineHeight: f32,
            pub m_IsDrivenLineSpacing: bool,
            pub m_lineSpacingMax: f32,
            pub m_paragraphSpacing: f32,
            pub m_charWidthMaxAdj: f32,
            pub m_charWidthAdjDelta: f32,
            pub m_TextWrappingMode: crate::TMPro::TextWrappingModes,
            pub m_isCharacterWrappingEnabled: bool,
            pub m_isNonBreakingSpace: bool,
            pub m_isIgnoringAlignment: bool,
            pub m_wordWrappingRatios: f32,
            pub m_overflowMode: crate::TMPro::TextOverflowModes,
            pub m_firstOverflowCharacterIndex: i32,
            pub m_linkedTextComponent: __il::Gc<crate::TMPro::TMP_Text>,
            pub parentLinkedComponent: __il::Gc<crate::TMPro::TMP_Text>,
            pub m_isTextTruncated: bool,
            pub m_enableKerning: bool,
            pub m_LastBaseGlyphIndex: i32,
            pub m_ActiveFontFeatures: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::TextCore::OTL_FeatureTag>>,
            pub m_enableExtraPadding: bool,
            pub checkPaddingRequired: bool,
            pub m_isRichText: bool,
            pub m_EmojiFallbackSupport: bool,
            pub m_parseCtrlCharacters: bool,
            pub m_isOverlay: bool,
            pub m_isOrthographic: bool,
            pub m_isCullingEnabled: bool,
            pub m_isMaskingEnabled: bool,
            pub isMaskUpdateRequired: bool,
            pub m_ignoreCulling: bool,
            pub m_horizontalMapping: crate::TMPro::TextureMappingOptions,
            pub m_verticalMapping: crate::TMPro::TextureMappingOptions,
            pub m_uvLineOffset: f32,
            pub m_renderMode: crate::TMPro::TextRenderFlags,
            pub m_geometrySortingOrder: crate::TMPro::VertexSortingOrder,
            pub m_IsTextObjectScaleStatic: bool,
            pub m_VertexBufferAutoSizeReduction: bool,
            pub m_firstVisibleCharacter: i32,
            pub m_maxVisibleCharacters: i32,
            pub m_maxVisibleWords: i32,
            pub m_maxVisibleLines: i32,
            pub m_useMaxVisibleDescender: bool,
            pub m_pageToDisplay: i32,
            pub m_isNewPage: bool,
            pub m_margin: crate::UnityEngine::Vector4,
            pub m_marginLeft: f32,
            pub m_marginRight: f32,
            pub m_marginWidth: f32,
            pub m_marginHeight: f32,
            pub m_width: f32,
            pub m_textInfo: __il::Gc<crate::TMPro::TMP_TextInfo>,
            pub m_havePropertiesChanged: bool,
            pub m_isUsingLegacyAnimationComponent: bool,
            pub m_transform: __il::Gc<crate::UnityEngine::Transform>,
            pub m_rectTransform: __il::Gc<crate::UnityEngine::RectTransform>,
            pub m_PreviousRectTransformSize: crate::UnityEngine::Vector2,
            pub m_PreviousPivotPosition: crate::UnityEngine::Vector2,
            pub _autoSizeTextContainer_k__BackingField: bool,
            pub m_autoSizeTextContainer: bool,
            pub m_mesh: __il::Gc<crate::UnityEngine::Mesh>,
            pub m_isVolumetricText: bool,
            pub OnPreRenderText: __il::Gc<crate::System::Action_1<__il::Gc<crate::TMPro::TMP_TextInfo>>>,
            pub m_spriteAnimator: __il::Gc<crate::TMPro::TMP_SpriteAnimator>,
            pub m_flexibleHeight: f32,
            pub m_flexibleWidth: f32,
            pub m_minWidth: f32,
            pub m_minHeight: f32,
            pub m_maxWidth: f32,
            pub m_maxHeight: f32,
            pub m_LayoutElement: __il::Gc<crate::UnityEngine::UI::LayoutElement>,
            pub m_preferredWidth: f32,
            pub m_RenderedWidth: f32,
            pub m_isPreferredWidthDirty: bool,
            pub m_preferredHeight: f32,
            pub m_RenderedHeight: f32,
            pub m_isPreferredHeightDirty: bool,
            pub m_isCalculatingPreferredValues: bool,
            pub m_layoutPriority: i32,
            pub m_isLayoutDirty: bool,
            pub m_isAwake: bool,
            pub m_isWaitingOnResourceLoad: bool,
            pub m_inputSource: crate::TMPro::TMP_Text_TextInputSources,
            pub m_fontScaleMultiplier: f32,
            pub tag_LineIndent: f32,
            pub tag_Indent: f32,
            pub m_indentStack: crate::TMPro::TMP_TextProcessingStack_1<f32>,
            pub tag_NoParsing: bool,
            pub m_isTextLayoutPhase: bool,
            pub m_FXRotation: crate::UnityEngine::Quaternion,
            pub m_FXScale: crate::UnityEngine::Vector3,
            pub m_TextProcessingArray: __il::Gc<__il::Il2CppArray<crate::TMPro::TMP_Text_TextProcessingElement>>,
            pub m_InternalTextProcessingArraySize: i32,
            pub m_internalCharacterInfo: __il::Gc<__il::Il2CppArray<crate::TMPro::TMP_CharacterInfo>>,
            pub m_totalCharacterCount: i32,
            pub m_characterCount: i32,
            pub m_firstCharacterOfLine: i32,
            pub m_firstVisibleCharacterOfLine: i32,
            pub m_lastCharacterOfLine: i32,
            pub m_lastVisibleCharacterOfLine: i32,
            pub m_lineNumber: i32,
            pub m_lineVisibleCharacterCount: i32,
            pub m_lineVisibleSpaceCount: i32,
            pub m_pageNumber: i32,
            pub m_PageAscender: f32,
            pub m_maxTextAscender: f32,
            pub m_maxCapHeight: f32,
            pub m_ElementAscender: f32,
            pub m_ElementDescender: f32,
            pub m_maxLineAscender: f32,
            pub m_maxLineDescender: f32,
            pub m_startOfLineAscender: f32,
            pub m_startOfLineDescender: f32,
            pub m_lineOffset: f32,
            pub m_meshExtents: crate::TMPro::Extents,
            pub m_htmlColor: crate::UnityEngine::Color32,
            pub m_colorStack: crate::TMPro::TMP_TextProcessingStack_1<crate::UnityEngine::Color32>,
            pub m_underlineColorStack: crate::TMPro::TMP_TextProcessingStack_1<crate::UnityEngine::Color32>,
            pub m_strikethroughColorStack: crate::TMPro::TMP_TextProcessingStack_1<crate::UnityEngine::Color32>,
            pub m_HighlightStateStack: crate::TMPro::TMP_TextProcessingStack_1<crate::TMPro::HighlightState>,
            pub m_colorGradientPreset: __il::Gc<crate::TMPro::TMP_ColorGradient>,
            pub m_colorGradientStack: crate::TMPro::TMP_TextProcessingStack_1<__il::Gc<crate::TMPro::TMP_ColorGradient>>,
            pub m_colorGradientPresetIsTinted: bool,
            pub m_tabSpacing: f32,
            pub m_spacing: f32,
            pub m_TextStyleStacks: __il::Gc<__il::Il2CppArray<crate::TMPro::TMP_TextProcessingStack_1<i32>>>,
            pub m_TextStyleStackDepth: i32,
            pub m_ItalicAngleStack: crate::TMPro::TMP_TextProcessingStack_1<i32>,
            pub m_ItalicAngle: i32,
            pub m_actionStack: crate::TMPro::TMP_TextProcessingStack_1<i32>,
            pub m_padding: f32,
            pub m_baselineOffset: f32,
            pub m_baselineOffsetStack: crate::TMPro::TMP_TextProcessingStack_1<f32>,
            pub m_xAdvance: f32,
            pub m_textElementType: crate::TMPro::TMP_TextElementType,
            pub m_cached_TextElement: __il::Gc<crate::TMPro::TMP_TextElement>,
            pub m_Ellipsis: crate::TMPro::TMP_Text_SpecialCharacter,
            pub m_Underline: crate::TMPro::TMP_Text_SpecialCharacter,
            pub m_defaultSpriteAsset: __il::Gc<crate::TMPro::TMP_SpriteAsset>,
            pub m_currentSpriteAsset: __il::Gc<crate::TMPro::TMP_SpriteAsset>,
            pub m_spriteCount: i32,
            pub m_spriteIndex: i32,
            pub m_spriteAnimationID: i32,
            pub m_ignoreActiveState: bool,
            pub m_TextBackingArray: crate::TMPro::TMP_Text_TextBackingContainer,
            pub k_Power: __il::Gc<__il::Il2CppArray<crate::System::Decimal>>,
        }
        types {
            #[cfg(feature = "TMPro+TMP_Text+CharacterSubstitution")]
            pub CharacterSubstitution = crate::TMPro::TMP_Text_CharacterSubstitution;
            #[cfg(feature = "TMPro+TMP_Text+MissingCharacterEventCallback")]
            pub MissingCharacterEventCallback = crate::TMPro::TMP_Text_MissingCharacterEventCallback;
            #[cfg(feature = "TMPro+TMP_Text+SpecialCharacter")]
            pub SpecialCharacter = crate::TMPro::TMP_Text_SpecialCharacter;
            #[cfg(feature = "TMPro+TMP_Text+TextBackingContainer")]
            pub TextBackingContainer = crate::TMPro::TMP_Text_TextBackingContainer;
            #[cfg(feature = "TMPro+TMP_Text+TextInputSources")]
            pub TextInputSources = crate::TMPro::TMP_Text_TextInputSources;
            #[cfg(feature = "TMPro+TMP_Text+TextProcessingElement")]
            pub TextProcessingElement = crate::TMPro::TMP_Text_TextProcessingElement;
        }
        methods {
            inst fn AddFloatToInternalTextBackingArray(value: f32, padding: i32, precision: i32, writeIndex: __il::ByRefMut<i32>);
            inst fn AddIntegerToInternalTextBackingArray(number: f64, padding: i32, writeIndex: __il::ByRefMut<i32>);
            inst fn AdjustLineOffset(startIndex: i32, endIndex: i32, offset: f32);
            virtual(115) fn CalculatePreferredValues(fontSize: __il::ByRefMut<f32>, marginSize: crate::UnityEngine::Vector2, isTextAutoSizingEnabled: bool, textWrapMode: crate::TMPro::TextWrappingModes) -> crate::UnityEngine::Vector2;
            virtual(129) fn ClearMesh_0() = "ClearMesh";
            virtual(130) fn ClearMesh__cordl_bool1(uploadGeometry: bool) = "ClearMesh";
            virtual(119) fn ComputeMarginSize();
            inst fn ConvertToFloat_ByRefMut1(chars: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, startIndex: i32, length: i32, lastIndex: __il::ByRefMut<i32>) -> f32 = "ConvertToFloat";
            inst fn ConvertToFloat_Il2CppArray_i32_i32_0(chars: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, startIndex: i32, length: i32) -> f32 = "ConvertToFloat";
            virtual(96) fn CreateMaterialInstance(source: __il::Gc<crate::UnityEngine::Material>) -> __il::Gc<crate::UnityEngine::Material>;
            virtual(49) fn CrossFadeAlpha(alpha: f32, duration: f32, ignoreTimeScale: bool);
            virtual(47) fn CrossFadeColor(targetColor: crate::UnityEngine::Color, duration: f32, ignoreTimeScale: bool, useAlpha: bool);
            virtual(128) fn DestroySubMeshObjects();
            inst fn DoMissingGlyphCallback(unicode: i32, stringIndex: i32, fontAsset: __il::Gc<crate::TMPro::TMP_FontAsset>);
            virtual(126) fn DrawTextHighlight(start: crate::UnityEngine::Vector3, end: crate::UnityEngine::Vector3, index: __il::ByRefMut<i32>, highlightColor: crate::UnityEngine::Color32);
            virtual(125) fn DrawUnderlineMesh(start: crate::UnityEngine::Vector3, end: crate::UnityEngine::Vector3, index: __il::ByRefMut<i32>, startScale: f32, endScale: f32, maxScale: f32, sdfScale: f32, underlineColor: crate::UnityEngine::Color32);
            virtual(123) fn FillCharacterVertexBuffers__cordl_bool1(i: i32, isVolumetric: bool) = "FillCharacterVertexBuffers";
            virtual(122) fn FillCharacterVertexBuffers_i32_0(i: i32) = "FillCharacterVertexBuffers";
            virtual(124) fn FillSpriteVertexBuffers(i: i32);
            virtual(106) fn ForceMeshUpdate(ignoreActiveState: bool, forceTextReparsing: bool);
            inst fn GetAttributeParameters(chars: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, startIndex: i32, length: i32, parameters: __il::ByRefMut<__il::Gc<__il::Il2CppArray<f32>>>) -> i32;
            virtual(117) fn GetCanvasSpaceClippingRect() -> crate::UnityEngine::Rect;
            virtual(116) fn GetCompoundBounds() -> crate::UnityEngine::Bounds;
            inst fn GetEllipsisSpecialCharacter(fontAsset: __il::Gc<crate::TMPro::TMP_FontAsset>);
            inst fn GetFontAssetForWeight(fontWeight: i32) -> __il::Gc<crate::TMPro::TMP_FontAsset>;
            inst fn GetMarkupTagHashCode_Il2CppArray0(styleDefinition: __il::Gc<__il::Il2CppArray<u32>>, readIndex: i32) -> i32 = "GetMarkupTagHashCode";
            inst fn GetMarkupTagHashCode_TMP_Text_TextBackingContainer1(styleDefinition: crate::TMPro::TMP_Text_TextBackingContainer, readIndex: i32) -> i32 = "GetMarkupTagHashCode";
            virtual(91) fn GetMaterial(mat: __il::Gc<crate::UnityEngine::Material>) -> __il::Gc<crate::UnityEngine::Material>;
            virtual(95) fn GetMaterials(mats: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Material>>>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Material>>>;
            virtual(103) fn GetPaddingForMaterial_0() -> f32 = "GetPaddingForMaterial";
            virtual(104) fn GetPaddingForMaterial_Material1(mat: __il::Gc<crate::UnityEngine::Material>) -> f32 = "GetPaddingForMaterial";
            virtual(131) fn GetParsedText() -> __il::Gc<__il::Il2CppString>;
            inst fn GetPreferredHeight_0() -> f32 = "GetPreferredHeight";
            inst fn GetPreferredHeight_Vector2_1(margin: crate::UnityEngine::Vector2) -> f32 = "GetPreferredHeight";
            inst fn GetPreferredValues_0() -> crate::UnityEngine::Vector2 = "GetPreferredValues";
            inst fn GetPreferredValues_Il2CppString2(text: __il::Gc<__il::Il2CppString>) -> crate::UnityEngine::Vector2 = "GetPreferredValues";
            inst fn GetPreferredValues_Il2CppString_f32_f32_3(text: __il::Gc<__il::Il2CppString>, width: f32, height: f32) -> crate::UnityEngine::Vector2 = "GetPreferredValues";
            inst fn GetPreferredValues_f32_f32_1(width: f32, height: f32) -> crate::UnityEngine::Vector2 = "GetPreferredValues";
            inst fn GetPreferredWidth_0() -> f32 = "GetPreferredWidth";
            inst fn GetPreferredWidth_Vector2_1(margin: crate::UnityEngine::Vector2) -> f32 = "GetPreferredWidth";
            inst fn GetPreferredWidth_Vector2_TextWrappingModes2(margin: crate::UnityEngine::Vector2, wrapMode: crate::TMPro::TextWrappingModes) -> f32 = "GetPreferredWidth";
            inst fn GetRenderedHeight_0() -> f32 = "GetRenderedHeight";
            inst fn GetRenderedHeight__cordl_bool1(onlyVisibleCharacters: bool) -> f32 = "GetRenderedHeight";
            inst fn GetRenderedValues_0() -> crate::UnityEngine::Vector2 = "GetRenderedValues";
            inst fn GetRenderedValues__cordl_bool1(onlyVisibleCharacters: bool) -> crate::UnityEngine::Vector2 = "GetRenderedValues";
            inst fn GetRenderedWidth_0() -> f32 = "GetRenderedWidth";
            inst fn GetRenderedWidth__cordl_bool1(onlyVisibleCharacters: bool) -> f32 = "GetRenderedWidth";
            virtual(93) fn GetSharedMaterials() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Material>>>;
            inst fn GetSpecialCharacters(fontAsset: __il::Gc<crate::TMPro::TMP_FontAsset>);
            inst fn GetStyle(hashCode: i32) -> __il::Gc<crate::TMPro::TMP_Style>;
            inst fn GetStyleHashCode_ByRefMut_i32_ByRefMut0(text: __il::ByRefMut<__il::Gc<__il::Il2CppArray<u32>>>, index: i32, closeIndex: __il::ByRefMut<i32>) -> i32 = "GetStyleHashCode";
            inst fn GetStyleHashCode_ByRefMut_i32_ByRefMut1(text: __il::ByRefMut<crate::TMPro::TMP_Text_TextBackingContainer>, index: i32, closeIndex: __il::ByRefMut<i32>) -> i32 = "GetStyleHashCode";
            inst fn GetTextBounds_0() -> crate::UnityEngine::Bounds = "GetTextBounds";
            inst fn GetTextBounds__cordl_bool1(onlyVisibleCharacters: bool) -> crate::UnityEngine::Bounds = "GetTextBounds";
            virtual(105) fn GetTextContainerLocalCorners() -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector3>>;
            inst fn GetTextElement(unicode: u32, fontAsset: __il::Gc<crate::TMPro::TMP_FontAsset>, fontStyle: crate::TMPro::FontStyles, fontWeight: crate::TMPro::FontWeight, isUsingAlternativeTypeface: __il::ByRefMut<bool>) -> __il::Gc<crate::TMPro::TMP_TextElement>;
            virtual(118) fn GetTextInfo(text: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::TMPro::TMP_TextInfo>;
            inst fn GetUTF16_Il2CppArray0(text: __il::Gc<__il::Il2CppArray<u32>>, i: i32) -> u32 = "GetUTF16";
            inst fn GetUTF16_TMP_Text_TextBackingContainer1(text: crate::TMPro::TMP_Text_TextBackingContainer, i: i32) -> u32 = "GetUTF16";
            inst fn GetUTF32_Il2CppArray0(text: __il::Gc<__il::Il2CppArray<u32>>, i: i32) -> u32 = "GetUTF32";
            inst fn GetUTF32_TMP_Text_TextBackingContainer1(text: crate::TMPro::TMP_Text_TextBackingContainer, i: i32) -> u32 = "GetUTF32";
            inst fn GetUnderlineSpecialCharacter(fontAsset: __il::Gc<crate::TMPro::TMP_FontAsset>);
            inst fn HexCharsToColor_Il2CppArray_i32_0(hexChars: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, tagCount: i32) -> crate::UnityEngine::Color32 = "HexCharsToColor";
            inst fn HexCharsToColor_i32_1(hexChars: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, startIndex: i32, length: i32) -> crate::UnityEngine::Color32 = "HexCharsToColor";
            inst fn HexToInt(hex: __il::Il2CppChar) -> u32;
            inst fn InsertClosingStyleTag(charBuffer: __il::ByRefMut<__il::Gc<__il::Il2CppArray<crate::TMPro::TMP_Text_TextProcessingElement>>>, writeIndex: __il::ByRefMut<i32>);
            inst fn InsertClosingTextStyle(style: __il::Gc<crate::TMPro::TMP_Style>, charBuffer: __il::ByRefMut<__il::Gc<__il::Il2CppArray<crate::TMPro::TMP_Text_TextProcessingElement>>>, writeIndex: __il::ByRefMut<i32>);
            inst fn InsertNewLine(i: i32, baseScale: f32, currentElementScale: f32, currentEmScale: f32, boldSpacingAdjustment: f32, characterSpacingAdjustment: f32, width: f32, lineGap: f32, isMaxVisibleDescenderSet: __il::ByRefMut<bool>, maxVisibleDescender: __il::ByRefMut<f32>);
            inst fn InsertOpeningStyleTag(style: __il::Gc<crate::TMPro::TMP_Style>, charBuffer: __il::ByRefMut<__il::Gc<__il::Il2CppArray<crate::TMPro::TMP_Text_TextProcessingElement>>>, writeIndex: __il::ByRefMut<i32>);
            inst fn InsertOpeningTextStyle(style: __il::Gc<crate::TMPro::TMP_Style>, charBuffer: __il::ByRefMut<__il::Gc<__il::Il2CppArray<crate::TMPro::TMP_Text_TextProcessingElement>>>, writeIndex: __il::ByRefMut<i32>);
            inst fn InsertTextStyleInTextProcessingArray(charBuffer: __il::ByRefMut<__il::Gc<__il::Il2CppArray<crate::TMPro::TMP_Text_TextProcessingElement>>>, writeIndex: __il::ByRefMut<i32>, styleDefinition: __il::Gc<__il::Il2CppArray<u32>>);
            virtual(113) fn InternalCrossFadeAlpha(alpha: f32, duration: f32, ignoreTimeScale: bool);
            virtual(112) fn InternalCrossFadeColor(targetColor: crate::UnityEngine::Color, duration: f32, ignoreTimeScale: bool, useAlpha: bool);
            inst fn InternalTextBackingArrayToString() -> __il::Gc<__il::Il2CppString>;
            virtual(132) fn InternalUpdate();
            inst fn IsSelfOrLinkedAncestor(targetTextComponent: __il::Gc<crate::TMPro::TMP_Text>) -> bool;
            inst fn IsValidUTF16(text: crate::TMPro::TMP_Text_TextBackingContainer, index: i32) -> bool;
            inst fn IsValidUTF32(text: crate::TMPro::TMP_Text_TextBackingContainer, index: i32) -> bool;
            inst fn LoadDefaultSettings();
            virtual(89) fn LoadFontAsset();
            ctor fn New();
            inst fn PackUV_f32_0(x: f32, y: f32, scale: f32) -> crate::UnityEngine::Vector2 = "PackUV";
            inst fn PackUV_f32_f32_1(x: f32, y: f32) -> f32 = "PackUV";
            inst fn ParseInputText();
            inst fn PopulateTextBackingArray_Il2CppArray_i32_i32_3(sourceText: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, start: i32, length: i32) = "PopulateTextBackingArray";
            inst fn PopulateTextBackingArray_Il2CppString0(sourceText: __il::Gc<__il::Il2CppString>) = "PopulateTextBackingArray";
            inst fn PopulateTextBackingArray_Il2CppString_i32_i32_1(sourceText: __il::Gc<__il::Il2CppString>, start: i32, length: i32) = "PopulateTextBackingArray";
            inst fn PopulateTextBackingArray_StringBuilder_i32_i32_2(sourceText: __il::Gc<crate::System::Text::StringBuilder>, start: i32, length: i32) = "PopulateTextBackingArray";
            inst fn PopulateTextProcessingArray();
            inst fn ReleaseLinkedTextComponent(targetTextComponent: __il::Gc<crate::TMPro::TMP_Text>);
            inst fn ReplaceClosingStyleTag(charBuffer: __il::ByRefMut<__il::Gc<__il::Il2CppArray<crate::TMPro::TMP_Text_TextProcessingElement>>>, writeIndex: __il::ByRefMut<i32>);
            inst fn ReplaceOpeningStyleTag_ByRefMut_i32_ByRefMut_ByRefMut_ByRefMut0(sourceText: __il::ByRefMut<crate::TMPro::TMP_Text_TextBackingContainer>, srcIndex: i32, srcOffset: __il::ByRefMut<i32>, charBuffer: __il::ByRefMut<__il::Gc<__il::Il2CppArray<crate::TMPro::TMP_Text_TextProcessingElement>>>, writeIndex: __il::ByRefMut<i32>) -> bool = "ReplaceOpeningStyleTag";
            inst fn ReplaceOpeningStyleTag_ByRefMut_i32_ByRefMut_ByRefMut_ByRefMut1(sourceText: __il::ByRefMut<__il::Gc<__il::Il2CppArray<u32>>>, srcIndex: i32, srcOffset: __il::ByRefMut<i32>, charBuffer: __il::ByRefMut<__il::Gc<__il::Il2CppArray<crate::TMPro::TMP_Text_TextProcessingElement>>>, writeIndex: __il::ByRefMut<i32>) -> bool = "ReplaceOpeningStyleTag";
            inst fn ReplaceTagWithCharacter(chars: __il::Gc<__il::Il2CppArray<i32>>, insertionIndex: i32, tagLength: i32, c: __il::Il2CppChar);
            inst fn ResizeInternalArray_ByRefMut0<T>(array: __il::ByRefMut<__il::Gc<__il::Il2CppArray<T>>>) = "ResizeInternalArray";
            inst fn ResizeInternalArray_i32_1<T>(array: __il::ByRefMut<__il::Gc<__il::Il2CppArray<T>>>, _cordl_size: i32) = "ResizeInternalArray";
            inst fn ResizeLineExtents(_cordl_size: i32);
            inst fn RestoreWordWrappingState(state: __il::ByRefMut<crate::TMPro::WordWrapState>) -> i32;
            virtual(120) fn SaveGlyphVertexInfo(padding: f32, style_padding: f32, vertexColor: crate::UnityEngine::Color32);
            virtual(121) fn SaveSpriteVertexInfo(vertexColor: crate::UnityEngine::Color32);
            inst fn SaveWordWrappingState(state: __il::ByRefMut<crate::TMPro::WordWrapState>, index: i32, count: i32);
            virtual(127) fn SetActiveSubMeshes(state: bool);
            virtual(114) fn SetArraySizes(unicodeChars: __il::Gc<__il::Il2CppArray<crate::TMPro::TMP_Text_TextProcessingElement>>) -> i32;
            inst fn SetCharArray_Il2CppArray0(sourceText: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>) = "SetCharArray";
            inst fn SetCharArray_i32_i32_1(sourceText: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, start: i32, length: i32) = "SetCharArray";
            virtual(101) fn SetCulling();
            virtual(97) fn SetFaceColor(color: crate::UnityEngine::Color32);
            virtual(92) fn SetFontBaseMaterial(mat: __il::Gc<crate::UnityEngine::Material>);
            virtual(98) fn SetOutlineColor(color: crate::UnityEngine::Color32);
            virtual(99) fn SetOutlineThickness(thickness: f32);
            virtual(100) fn SetShaderDepth();
            virtual(90) fn SetSharedMaterial(mat: __il::Gc<crate::UnityEngine::Material>);
            virtual(94) fn SetSharedMaterials(materials: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Material>>>);
            inst fn SetTextInternal(sourceText: __il::Gc<__il::Il2CppString>);
            inst fn SetTextSortingOrder_Il2CppArray1(order: __il::Gc<__il::Il2CppArray<i32>>) = "SetTextSortingOrder";
            inst fn SetTextSortingOrder_VertexSortingOrder0(order: crate::TMPro::VertexSortingOrder) = "SetTextSortingOrder";
            inst fn SetText_Il2CppArray12(sourceText: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>) = "SetText";
            inst fn SetText_Il2CppArray_i32_i32_13(sourceText: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, start: i32, length: i32) = "SetText";
            inst fn SetText_Il2CppString0(sourceText: __il::Gc<__il::Il2CppString>) = "SetText";
            inst fn SetText_Il2CppString__cordl_bool1(sourceText: __il::Gc<__il::Il2CppString>, syncTextInputBox: bool) = "SetText";
            inst fn SetText_Il2CppString_f32_2(sourceText: __il::Gc<__il::Il2CppString>, arg0: f32) = "SetText";
            inst fn SetText_Il2CppString_f32_f32_3(sourceText: __il::Gc<__il::Il2CppString>, arg0: f32, arg1: f32) = "SetText";
            inst fn SetText_Il2CppString_f32_f32_f32_4(sourceText: __il::Gc<__il::Il2CppString>, arg0: f32, arg1: f32, arg2: f32) = "SetText";
            inst fn SetText_Il2CppString_f32_f32_f32_f32_5(sourceText: __il::Gc<__il::Il2CppString>, arg0: f32, arg1: f32, arg2: f32, arg3: f32) = "SetText";
            inst fn SetText_Il2CppString_f32_f32_f32_f32_f32_6(sourceText: __il::Gc<__il::Il2CppString>, arg0: f32, arg1: f32, arg2: f32, arg3: f32, arg4: f32) = "SetText";
            inst fn SetText_Il2CppString_f32_f32_f32_f32_f32_f32_7(sourceText: __il::Gc<__il::Il2CppString>, arg0: f32, arg1: f32, arg2: f32, arg3: f32, arg4: f32, arg5: f32) = "SetText";
            inst fn SetText_Il2CppString_f32_f32_f32_f32_f32_f32_f32_8(sourceText: __il::Gc<__il::Il2CppString>, arg0: f32, arg1: f32, arg2: f32, arg3: f32, arg4: f32, arg5: f32, arg6: f32) = "SetText";
            inst fn SetText_Il2CppString_f32_f32_f32_f32_f32_f32_f32_f32_9(sourceText: __il::Gc<__il::Il2CppString>, arg0: f32, arg1: f32, arg2: f32, arg3: f32, arg4: f32, arg5: f32, arg6: f32, arg7: f32) = "SetText";
            inst fn SetText_StringBuilder10(sourceText: __il::Gc<crate::System::Text::StringBuilder>) = "SetText";
            inst fn SetText_StringBuilder_i32_i32_11(sourceText: __il::Gc<crate::System::Text::StringBuilder>, start: i32, length: i32) = "SetText";
            inst fn SetVertexColorGradient(gradient: __il::Gc<crate::TMPro::TMP_ColorGradient>);
            virtual(110) fn SetVertices(vertices: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector3>>);
            virtual(102) fn UpdateCulling();
            virtual(107) fn UpdateGeometry(mesh: __il::Gc<crate::UnityEngine::Mesh>, index: i32);
            virtual(111) fn UpdateMeshPadding();
            virtual(109) fn UpdateVertexData_1() = "UpdateVertexData";
            virtual(108) fn UpdateVertexData_TMP_VertexDataUpdateFlags0(flags: crate::TMPro::TMP_VertexDataUpdateFlags) = "UpdateVertexData";
            inst fn ValidateHtmlTag(chars: __il::Gc<__il::Il2CppArray<crate::TMPro::TMP_Text_TextProcessingElement>>, startIndex: i32, endIndex: __il::ByRefMut<i32>) -> bool;
            inst fn _ctor() = ".ctor";
            static fn add_OnFontAssetRequest(value: __il::Gc<crate::System::Func_3<i32, __il::Gc<__il::Il2CppString>, __il::Gc<crate::TMPro::TMP_FontAsset>>>);
            static fn add_OnMissingCharacter(value: __il::Gc<crate::TMPro::TMP_Text_MissingCharacterEventCallback>);
            virtual(78) fn add_OnPreRenderText(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::TMPro::TMP_TextInfo>>>);
            static fn add_OnSpriteAssetRequest(value: __il::Gc<crate::System::Func_3<i32, __il::Gc<__il::Il2CppString>, __il::Gc<crate::TMPro::TMP_SpriteAsset>>>);
            inst fn get_alignment() -> crate::TMPro::TextAlignmentOptions;
            inst fn get_alpha() -> f32;
            virtual(75) fn get_autoSizeTextContainer() -> bool;
            inst fn get_bounds() -> crate::UnityEngine::Bounds;
            inst fn get_characterHorizontalScale() -> f32;
            inst fn get_characterSpacing() -> f32;
            inst fn get_characterWidthAdjustment() -> f32;
            virtual(22) fn get_color() -> crate::UnityEngine::Color;
            inst fn get_colorGradient() -> crate::TMPro::VertexGradient;
            inst fn get_colorGradientPreset() -> __il::Gc<crate::TMPro::TMP_ColorGradient>;
            inst fn get_emojiFallbackSupport() -> bool;
            inst fn get_enableAutoSizing() -> bool;
            inst fn get_enableCulling() -> bool;
            inst fn get_enableKerning() -> bool;
            inst fn get_enableVertexGradient() -> bool;
            inst fn get_enableWordWrapping() -> bool;
            inst fn get_extraPadding() -> bool;
            inst fn get_faceColor() -> crate::UnityEngine::Color32;
            inst fn get_firstOverflowCharacterIndex() -> i32;
            inst fn get_firstVisibleCharacter() -> i32;
            inst fn get_flexibleHeight() -> f32;
            inst fn get_flexibleWidth() -> f32;
            inst fn get_font() -> __il::Gc<crate::TMPro::TMP_FontAsset>;
            inst fn get_fontFeatures() -> __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::TextCore::OTL_FeatureTag>>;
            inst fn get_fontMaterial() -> __il::Gc<crate::UnityEngine::Material>;
            virtual(71) fn get_fontMaterials() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Material>>>;
            virtual(67) fn get_fontSharedMaterial() -> __il::Gc<crate::UnityEngine::Material>;
            virtual(69) fn get_fontSharedMaterials() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Material>>>;
            inst fn get_fontSize() -> f32;
            inst fn get_fontSizeMax() -> f32;
            inst fn get_fontSizeMin() -> f32;
            inst fn get_fontStyle() -> crate::TMPro::FontStyles;
            inst fn get_fontWeight() -> crate::TMPro::FontWeight;
            inst fn get_geometrySortingOrder() -> crate::TMPro::VertexSortingOrder;
            inst fn get_havePropertiesChanged() -> bool;
            inst fn get_horizontalAlignment() -> crate::TMPro::HorizontalAlignmentOptions;
            inst fn get_horizontalMapping() -> crate::TMPro::TextureMappingOptions;
            inst fn get_ignoreVisibility() -> bool;
            inst fn get_isOrthographic() -> bool;
            inst fn get_isOverlay() -> bool;
            inst fn get_isRightToLeftText() -> bool;
            inst fn get_isTextObjectScaleStatic() -> bool;
            inst fn get_isTextOverflowing() -> bool;
            inst fn get_isTextTruncated() -> bool;
            inst fn get_isUsingBold() -> bool;
            inst fn get_isUsingLegacyAnimationComponent() -> bool;
            inst fn get_isVolumetricText() -> bool;
            inst fn get_layoutElement() -> __il::Gc<crate::UnityEngine::UI::LayoutElement>;
            inst fn get_layoutPriority() -> i32;
            inst fn get_lineSpacing() -> f32;
            inst fn get_lineSpacingAdjustment() -> f32;
            inst fn get_linkedTextComponent() -> __il::Gc<crate::TMPro::TMP_Text>;
            inst fn get_mappingUvLineOffset() -> f32;
            virtual(73) fn get_margin() -> crate::UnityEngine::Vector4;
            inst fn get_maxHeight() -> f32;
            inst fn get_maxVisibleCharacters() -> i32;
            inst fn get_maxVisibleLines() -> i32;
            inst fn get_maxVisibleWords() -> i32;
            inst fn get_maxWidth() -> f32;
            virtual(77) fn get_mesh() -> __il::Gc<crate::UnityEngine::Mesh>;
            inst fn get_minHeight() -> f32;
            inst fn get_minWidth() -> f32;
            inst fn get_outlineColor() -> crate::UnityEngine::Color32;
            inst fn get_outlineWidth() -> f32;
            inst fn get_overflowMode() -> crate::TMPro::TextOverflowModes;
            inst fn get_overrideColorTags() -> bool;
            inst fn get_pageToDisplay() -> i32;
            inst fn get_paragraphSpacing() -> f32;
            inst fn get_parseCtrlCharacters() -> bool;
            inst fn get_pixelsPerUnit() -> f32;
            virtual(85) fn get_preferredHeight() -> f32;
            virtual(84) fn get_preferredWidth() -> f32;
            inst fn get_rectTransform() -> __il::Gc<crate::UnityEngine::RectTransform>;
            inst fn get_renderMode() -> crate::TMPro::TextRenderFlags;
            virtual(87) fn get_renderedHeight() -> f32;
            virtual(86) fn get_renderedWidth() -> f32;
            inst fn get_richText() -> bool;
            inst fn get_spriteAnimator() -> __il::Gc<crate::TMPro::TMP_SpriteAnimator>;
            inst fn get_spriteAsset() -> __il::Gc<crate::TMPro::TMP_SpriteAsset>;
            inst fn get_styleSheet() -> __il::Gc<crate::TMPro::TMP_StyleSheet>;
            virtual(65) fn get_text() -> __il::Gc<__il::Il2CppString>;
            inst fn get_textBounds() -> crate::UnityEngine::Bounds;
            inst fn get_textInfo() -> __il::Gc<crate::TMPro::TMP_TextInfo>;
            inst fn get_textPreprocessor() -> __il::Gc<crate::TMPro::ITextPreprocessor>;
            inst fn get_textStyle() -> __il::Gc<crate::TMPro::TMP_Style>;
            inst fn get_textWrappingMode() -> crate::TMPro::TextWrappingModes;
            inst fn get_tintAllSprites() -> bool;
            inst fn get_transform() -> __il::Gc<crate::UnityEngine::Transform>;
            inst fn get_useMaxVisibleDescender() -> bool;
            inst fn get_vertexBufferAutoSizeReduction() -> bool;
            inst fn get_verticalAlignment() -> crate::TMPro::VerticalAlignmentOptions;
            inst fn get_verticalMapping() -> crate::TMPro::TextureMappingOptions;
            inst fn get_wordSpacing() -> f32;
            inst fn get_wordWrappingRatios() -> f32;
            static fn remove_OnFontAssetRequest(value: __il::Gc<crate::System::Func_3<i32, __il::Gc<__il::Il2CppString>, __il::Gc<crate::TMPro::TMP_FontAsset>>>);
            static fn remove_OnMissingCharacter(value: __il::Gc<crate::TMPro::TMP_Text_MissingCharacterEventCallback>);
            virtual(79) fn remove_OnPreRenderText(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::TMPro::TMP_TextInfo>>>);
            static fn remove_OnSpriteAssetRequest(value: __il::Gc<crate::System::Func_3<i32, __il::Gc<__il::Il2CppString>, __il::Gc<crate::TMPro::TMP_SpriteAsset>>>);
            inst fn set_alignment(value: crate::TMPro::TextAlignmentOptions);
            inst fn set_alpha(value: f32);
            virtual(76) fn set_autoSizeTextContainer(value: bool);
            inst fn set_characterHorizontalScale(value: f32);
            inst fn set_characterSpacing(value: f32);
            inst fn set_characterWidthAdjustment(value: f32);
            virtual(23) fn set_color(value: crate::UnityEngine::Color);
            inst fn set_colorGradient(value: crate::TMPro::VertexGradient);
            inst fn set_colorGradientPreset(value: __il::Gc<crate::TMPro::TMP_ColorGradient>);
            inst fn set_emojiFallbackSupport(value: bool);
            inst fn set_enableAutoSizing(value: bool);
            inst fn set_enableCulling(value: bool);
            inst fn set_enableKerning(value: bool);
            inst fn set_enableVertexGradient(value: bool);
            inst fn set_enableWordWrapping(value: bool);
            inst fn set_extraPadding(value: bool);
            inst fn set_faceColor(value: crate::UnityEngine::Color32);
            inst fn set_firstVisibleCharacter(value: i32);
            inst fn set_font(value: __il::Gc<crate::TMPro::TMP_FontAsset>);
            inst fn set_fontFeatures(value: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::TextCore::OTL_FeatureTag>>);
            inst fn set_fontMaterial(value: __il::Gc<crate::UnityEngine::Material>);
            virtual(72) fn set_fontMaterials(value: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Material>>>);
            virtual(68) fn set_fontSharedMaterial(value: __il::Gc<crate::UnityEngine::Material>);
            virtual(70) fn set_fontSharedMaterials(value: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Material>>>);
            inst fn set_fontSize(value: f32);
            inst fn set_fontSizeMax(value: f32);
            inst fn set_fontSizeMin(value: f32);
            inst fn set_fontStyle(value: crate::TMPro::FontStyles);
            inst fn set_fontWeight(value: crate::TMPro::FontWeight);
            inst fn set_geometrySortingOrder(value: crate::TMPro::VertexSortingOrder);
            inst fn set_havePropertiesChanged(value: bool);
            inst fn set_horizontalAlignment(value: crate::TMPro::HorizontalAlignmentOptions);
            inst fn set_horizontalMapping(value: crate::TMPro::TextureMappingOptions);
            inst fn set_ignoreVisibility(value: bool);
            inst fn set_isOrthographic(value: bool);
            inst fn set_isOverlay(value: bool);
            inst fn set_isRightToLeftText(value: bool);
            inst fn set_isTextObjectScaleStatic(value: bool);
            inst fn set_isUsingLegacyAnimationComponent(value: bool);
            inst fn set_isVolumetricText(value: bool);
            inst fn set_lineSpacing(value: f32);
            inst fn set_lineSpacingAdjustment(value: f32);
            inst fn set_linkedTextComponent(value: __il::Gc<crate::TMPro::TMP_Text>);
            inst fn set_mappingUvLineOffset(value: f32);
            virtual(74) fn set_margin(value: crate::UnityEngine::Vector4);
            inst fn set_maxVisibleCharacters(value: i32);
            inst fn set_maxVisibleLines(value: i32);
            inst fn set_maxVisibleWords(value: i32);
            inst fn set_outlineColor(value: crate::UnityEngine::Color32);
            inst fn set_outlineWidth(value: f32);
            inst fn set_overflowMode(value: crate::TMPro::TextOverflowModes);
            inst fn set_overrideColorTags(value: bool);
            inst fn set_pageToDisplay(value: i32);
            inst fn set_paragraphSpacing(value: f32);
            inst fn set_parseCtrlCharacters(value: bool);
            inst fn set_renderMode(value: crate::TMPro::TextRenderFlags);
            inst fn set_richText(value: bool);
            inst fn set_spriteAsset(value: __il::Gc<crate::TMPro::TMP_SpriteAsset>);
            inst fn set_styleSheet(value: __il::Gc<crate::TMPro::TMP_StyleSheet>);
            virtual(66) fn set_text(value: __il::Gc<__il::Il2CppString>);
            inst fn set_textPreprocessor(value: __il::Gc<crate::TMPro::ITextPreprocessor>);
            inst fn set_textStyle(value: __il::Gc<crate::TMPro::TMP_Style>);
            inst fn set_textWrappingMode(value: crate::TMPro::TextWrappingModes);
            inst fn set_tintAllSprites(value: bool);
            inst fn set_useMaxVisibleDescender(value: bool);
            inst fn set_vertexBufferAutoSizeReduction(value: bool);
            inst fn set_verticalAlignment(value: crate::TMPro::VerticalAlignmentOptions);
            inst fn set_verticalMapping(value: crate::TMPro::TextureMappingOptions);
            inst fn set_wordSpacing(value: f32);
            inst fn set_wordWrappingRatios(value: f32);
        }
    }
}
#[cfg(feature = "cordl_class_TMPro+TMP_Text+CharacterSubstitution")]
cordl_type! {
    #[il2cpp("TMPro", "TMP_Text/CharacterSubstitution", feature = "TMPro+TMP_Text+CharacterSubstitution")]
    struct TMP_Text_CharacterSubstitution {
        fields {
            pub index: i32,
            pub unicode: u32,
        }
        methods {
            inst fn _ctor(index: i32, unicode: u32) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_TMPro+TMP_Text+MissingCharacterEventCallback")]
cordl_type! {
    #[il2cpp("TMPro", "TMP_Text/MissingCharacterEventCallback", feature = "TMPro+TMP_Text+MissingCharacterEventCallback")]
    class TMP_Text_MissingCharacterEventCallback: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(unicode: i32, stringIndex: i32, text: __il::Gc<__il::Il2CppString>, fontAsset: __il::Gc<crate::TMPro::TMP_FontAsset>, textComponent: __il::Gc<crate::TMPro::TMP_Text>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke(unicode: i32, stringIndex: i32, text: __il::Gc<__il::Il2CppString>, fontAsset: __il::Gc<crate::TMPro::TMP_FontAsset>, textComponent: __il::Gc<crate::TMPro::TMP_Text>);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_TMPro+TMP_Text+SpecialCharacter")]
cordl_type! {
    #[il2cpp("TMPro", "TMP_Text/SpecialCharacter", feature = "TMPro+TMP_Text+SpecialCharacter")]
    struct TMP_Text_SpecialCharacter {
        fields {
            pub character: __il::Gc<crate::TMPro::TMP_Character>,
            pub fontAsset: __il::Gc<crate::TMPro::TMP_FontAsset>,
            pub material: __il::Gc<crate::UnityEngine::Material>,
            pub materialIndex: i32,
        }
        methods {
            inst fn _ctor(character: __il::Gc<crate::TMPro::TMP_Character>, materialIndex: i32) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_TMPro+TMP_Text+TextBackingContainer")]
cordl_type! {
    #[il2cpp("TMPro", "TMP_Text/TextBackingContainer", feature = "TMPro+TMP_Text+TextBackingContainer")]
    struct TMP_Text_TextBackingContainer {
        fields {
            pub m_Array: __il::Gc<__il::Il2CppArray<u32>>,
            pub m_Index: i32,
        }
        methods {
            inst fn Resize(_cordl_size: i32);
            inst fn _ctor(_cordl_size: i32) = ".ctor";
            inst fn get_Capacity() -> i32;
            inst fn get_Count() -> i32;
            inst fn get_Item(index: i32) -> u32;
            inst fn get_Text() -> __il::Gc<__il::Il2CppArray<u32>>;
            inst fn set_Count(value: i32);
            inst fn set_Item(index: i32, value: u32);
        }
    }
}
#[cfg(feature = "cordl_class_TMPro+TMP_Text+TextInputSources")]
cordl_type! {
    #[il2cpp("TMPro", "TMP_Text/TextInputSources")]
    enum TMP_Text_TextInputSources: i32 {
        SetText = 1i32,
        SetTextArray = 2i32,
        TextInputBox = 0i32,
        TextString = 3i32,
    }
}
#[cfg(feature = "cordl_class_TMPro+TMP_Text+TextProcessingElement")]
cordl_type! {
    #[il2cpp("TMPro", "TMP_Text/TextProcessingElement", feature = "TMPro+TMP_Text+TextProcessingElement")]
    struct TMP_Text_TextProcessingElement {
        fields {
            pub elementType: crate::TMPro::TextProcessingElementType,
            pub unicode: u32,
            pub stringIndex: i32,
            pub length: i32,
        }
    }
}
