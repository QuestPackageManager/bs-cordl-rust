use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+InlineStyleAccess")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "InlineStyleAccess", feature = "UnityEngine+UIElements+InlineStyleAccess")]
    class InlineStyleAccess: crate::UnityEngine::UIElements::StyleValueCollection {
        implements {
            crate::UnityEngine::UIElements::IStyle,
        }
        fields {
            pub m_ValuesManaged: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::StyleSheets::StyleValueManaged>>,
            pub _ve_k__BackingField: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
            pub m_HasInlineCursor: bool,
            pub m_InlineCursor: crate::UnityEngine::UIElements::StyleCursor,
            pub m_HasInlineTextShadow: bool,
            pub m_InlineTextShadow: crate::UnityEngine::UIElements::StyleTextShadow,
            pub m_HasInlineTextAutoSize: bool,
            pub m_InlineTextAutoSize: crate::UnityEngine::UIElements::StyleTextAutoSize,
            pub m_HasInlineTransformOrigin: bool,
            pub m_InlineTransformOrigin: crate::UnityEngine::UIElements::StyleTransformOrigin,
            pub m_HasInlineTranslate: bool,
            pub m_InlineTranslateOperation: crate::UnityEngine::UIElements::StyleTranslate,
            pub m_HasInlineRotate: bool,
            pub m_InlineRotateOperation: crate::UnityEngine::UIElements::StyleRotate,
            pub m_HasInlineScale: bool,
            pub m_InlineScale: crate::UnityEngine::UIElements::StyleScale,
            pub m_HasInlineBackgroundSize: bool,
            pub m_InlineBackgroundSize: crate::UnityEngine::UIElements::StyleBackgroundSize,
            pub m_HasInlineFilter: bool,
            pub m_InlineFilter: crate::UnityEngine::UIElements::StyleList_1<crate::UnityEngine::UIElements::FilterFunction>,
            pub m_InlineRule: crate::UnityEngine::UIElements::InlineStyleAccess_InlineRule,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+InlineStyleAccess+InlineRule")]
            pub InlineRule = crate::UnityEngine::UIElements::InlineStyleAccess_InlineRule;
        }
        methods {
            inst fn ApplyFromComputedStyle(id: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId, newStyle: __il::ByRefMut<crate::UnityEngine::UIElements::ComputedStyle>);
            inst fn ApplyInlineStyles(computedStyle: __il::ByRefMut<crate::UnityEngine::UIElements::ComputedStyle>);
            inst fn ApplyStyleBackgroundSize(backgroundSize: crate::UnityEngine::UIElements::StyleBackgroundSize);
            inst fn ApplyStyleCursor(cursor: crate::UnityEngine::UIElements::StyleCursor);
            inst fn ApplyStyleFilter(filter: crate::UnityEngine::UIElements::StyleList_1<crate::UnityEngine::UIElements::FilterFunction>);
            inst fn ApplyStyleRotate(rotate: crate::UnityEngine::UIElements::StyleRotate);
            inst fn ApplyStyleScale(scale: crate::UnityEngine::UIElements::StyleScale);
            inst fn ApplyStyleTextAutoSize(textAutoSize: crate::UnityEngine::UIElements::StyleTextAutoSize);
            inst fn ApplyStyleTextShadow(textShadow: crate::UnityEngine::UIElements::StyleTextShadow);
            inst fn ApplyStyleTransformOrigin(transformOrigin: crate::UnityEngine::UIElements::StyleTransformOrigin);
            inst fn ApplyStyleTranslate(translate: crate::UnityEngine::UIElements::StyleTranslate);
            inst fn ApplyStyleValue_StyleValue0(value: crate::UnityEngine::UIElements::StyleSheets::StyleValue) = "ApplyStyleValue";
            inst fn ApplyStyleValue_StyleValueManaged1(value: crate::UnityEngine::UIElements::StyleSheets::StyleValueManaged) = "ApplyStyleValue";
            virtual(1) fn Finalize();
            inst fn GetStyleList<T>(id: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId) -> crate::UnityEngine::UIElements::StyleList_1<T>;
            inst fn IsValueSet(id: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId) -> bool;
            ctor fn New(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
            inst fn RemoveInlineStyle(id: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId) -> bool;
            inst fn SetInlineBackgroundSize(inlineValue: crate::UnityEngine::UIElements::StyleBackgroundSize) -> bool;
            inst fn SetInlineCursor(inlineValue: crate::UnityEngine::UIElements::StyleCursor) -> bool;
            inst fn SetInlineFilter(inlineValue: crate::UnityEngine::UIElements::StyleList_1<crate::UnityEngine::UIElements::FilterFunction>) -> bool;
            inst fn SetInlineRotate(inlineValue: crate::UnityEngine::UIElements::StyleRotate) -> bool;
            inst fn SetInlineRule(sheet: __il::Gc<crate::UnityEngine::UIElements::StyleSheet>, rule: __il::Gc<crate::UnityEngine::UIElements::StyleRule>);
            inst fn SetInlineScale(inlineValue: crate::UnityEngine::UIElements::StyleScale) -> bool;
            inst fn SetInlineTextAutoSize(inlineValue: crate::UnityEngine::UIElements::StyleTextAutoSize) -> bool;
            inst fn SetInlineTextShadow(inlineValue: crate::UnityEngine::UIElements::StyleTextShadow) -> bool;
            inst fn SetInlineTransformOrigin(inlineValue: crate::UnityEngine::UIElements::StyleTransformOrigin) -> bool;
            inst fn SetInlineTranslate(inlineValue: crate::UnityEngine::UIElements::StyleTranslate) -> bool;
            inst fn SetStyleValueManaged(value: crate::UnityEngine::UIElements::StyleSheets::StyleValueManaged);
            inst fn SetStyleValue_StyleBackground7(id: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId, inlineValue: crate::UnityEngine::UIElements::StyleBackground) -> bool = "SetStyleValue";
            inst fn SetStyleValue_StyleBackgroundPosition0(id: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId, inlineValue: crate::UnityEngine::UIElements::StyleBackgroundPosition) -> bool = "SetStyleValue";
            inst fn SetStyleValue_StyleBackgroundRepeat1(id: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId, inlineValue: crate::UnityEngine::UIElements::StyleBackgroundRepeat) -> bool = "SetStyleValue";
            inst fn SetStyleValue_StyleColor5(id: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId, inlineValue: crate::UnityEngine::UIElements::StyleColor) -> bool = "SetStyleValue";
            inst fn SetStyleValue_StyleEnum_1_6<T>(id: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId, inlineValue: crate::UnityEngine::UIElements::StyleEnum_1<T>) -> bool = "SetStyleValue";
            inst fn SetStyleValue_StyleFloat3(id: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId, inlineValue: crate::UnityEngine::UIElements::StyleFloat) -> bool = "SetStyleValue";
            inst fn SetStyleValue_StyleFont9(id: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId, inlineValue: crate::UnityEngine::UIElements::StyleFont) -> bool = "SetStyleValue";
            inst fn SetStyleValue_StyleFontDefinition8(id: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId, inlineValue: crate::UnityEngine::UIElements::StyleFontDefinition) -> bool = "SetStyleValue";
            inst fn SetStyleValue_StyleInt4(id: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId, inlineValue: crate::UnityEngine::UIElements::StyleInt) -> bool = "SetStyleValue";
            inst fn SetStyleValue_StyleLength2(id: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId, inlineValue: crate::UnityEngine::UIElements::StyleLength) -> bool = "SetStyleValue";
            inst fn SetStyleValue_StyleList_1_11<T>(id: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId, inlineValue: crate::UnityEngine::UIElements::StyleList_1<T>) -> bool = "SetStyleValue";
            inst fn SetStyleValue_StyleMaterialDefinition10(id: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId, inlineValue: crate::UnityEngine::UIElements::StyleMaterialDefinition) -> bool = "SetStyleValue";
            inst fn SetStyleValue_StyleRatio12(id: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId, inlineValue: crate::UnityEngine::UIElements::StyleRatio) -> bool = "SetStyleValue";
            inst fn TryGetInlineBackgroundSize(value: __il::ByRefMut<crate::UnityEngine::UIElements::StyleBackgroundSize>) -> bool;
            inst fn TryGetInlineCursor(value: __il::ByRefMut<crate::UnityEngine::UIElements::StyleCursor>) -> bool;
            inst fn TryGetInlineFilter(value: __il::ByRefMut<crate::UnityEngine::UIElements::StyleList_1<crate::UnityEngine::UIElements::FilterFunction>>) -> bool;
            inst fn TryGetInlineRotate(value: __il::ByRefMut<crate::UnityEngine::UIElements::StyleRotate>) -> bool;
            inst fn TryGetInlineScale(value: __il::ByRefMut<crate::UnityEngine::UIElements::StyleScale>) -> bool;
            inst fn TryGetInlineTextAutoSize(value: __il::ByRefMut<crate::UnityEngine::UIElements::StyleTextAutoSize>) -> bool;
            inst fn TryGetInlineTextShadow(value: __il::ByRefMut<crate::UnityEngine::UIElements::StyleTextShadow>) -> bool;
            inst fn TryGetInlineTransformOrigin(value: __il::ByRefMut<crate::UnityEngine::UIElements::StyleTransformOrigin>) -> bool;
            inst fn TryGetInlineTranslate(value: __il::ByRefMut<crate::UnityEngine::UIElements::StyleTranslate>) -> bool;
            inst fn TryGetStyleValueManaged(id: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId, value: __il::ByRefMut<crate::UnityEngine::UIElements::StyleSheets::StyleValueManaged>) -> bool;
            inst fn UnityEngine_UIElements_IStyle_get_alignContent() -> crate::UnityEngine::UIElements::StyleEnum_1<crate::UnityEngine::UIElements::Align> = "UnityEngine.UIElements.IStyle.get_alignContent";
            inst fn UnityEngine_UIElements_IStyle_get_alignItems() -> crate::UnityEngine::UIElements::StyleEnum_1<crate::UnityEngine::UIElements::Align> = "UnityEngine.UIElements.IStyle.get_alignItems";
            inst fn UnityEngine_UIElements_IStyle_get_alignSelf() -> crate::UnityEngine::UIElements::StyleEnum_1<crate::UnityEngine::UIElements::Align> = "UnityEngine.UIElements.IStyle.get_alignSelf";
            inst fn UnityEngine_UIElements_IStyle_get_aspectRatio() -> crate::UnityEngine::UIElements::StyleRatio = "UnityEngine.UIElements.IStyle.get_aspectRatio";
            inst fn UnityEngine_UIElements_IStyle_get_backgroundColor() -> crate::UnityEngine::UIElements::StyleColor = "UnityEngine.UIElements.IStyle.get_backgroundColor";
            inst fn UnityEngine_UIElements_IStyle_get_backgroundImage() -> crate::UnityEngine::UIElements::StyleBackground = "UnityEngine.UIElements.IStyle.get_backgroundImage";
            inst fn UnityEngine_UIElements_IStyle_get_backgroundPositionX() -> crate::UnityEngine::UIElements::StyleBackgroundPosition = "UnityEngine.UIElements.IStyle.get_backgroundPositionX";
            inst fn UnityEngine_UIElements_IStyle_get_backgroundPositionY() -> crate::UnityEngine::UIElements::StyleBackgroundPosition = "UnityEngine.UIElements.IStyle.get_backgroundPositionY";
            inst fn UnityEngine_UIElements_IStyle_get_backgroundRepeat() -> crate::UnityEngine::UIElements::StyleBackgroundRepeat = "UnityEngine.UIElements.IStyle.get_backgroundRepeat";
            inst fn UnityEngine_UIElements_IStyle_get_backgroundSize() -> crate::UnityEngine::UIElements::StyleBackgroundSize = "UnityEngine.UIElements.IStyle.get_backgroundSize";
            inst fn UnityEngine_UIElements_IStyle_get_borderBottomColor() -> crate::UnityEngine::UIElements::StyleColor = "UnityEngine.UIElements.IStyle.get_borderBottomColor";
            inst fn UnityEngine_UIElements_IStyle_get_borderBottomLeftRadius() -> crate::UnityEngine::UIElements::StyleLength = "UnityEngine.UIElements.IStyle.get_borderBottomLeftRadius";
            inst fn UnityEngine_UIElements_IStyle_get_borderBottomRightRadius() -> crate::UnityEngine::UIElements::StyleLength = "UnityEngine.UIElements.IStyle.get_borderBottomRightRadius";
            inst fn UnityEngine_UIElements_IStyle_get_borderBottomWidth() -> crate::UnityEngine::UIElements::StyleFloat = "UnityEngine.UIElements.IStyle.get_borderBottomWidth";
            inst fn UnityEngine_UIElements_IStyle_get_borderLeftColor() -> crate::UnityEngine::UIElements::StyleColor = "UnityEngine.UIElements.IStyle.get_borderLeftColor";
            inst fn UnityEngine_UIElements_IStyle_get_borderLeftWidth() -> crate::UnityEngine::UIElements::StyleFloat = "UnityEngine.UIElements.IStyle.get_borderLeftWidth";
            inst fn UnityEngine_UIElements_IStyle_get_borderRightColor() -> crate::UnityEngine::UIElements::StyleColor = "UnityEngine.UIElements.IStyle.get_borderRightColor";
            inst fn UnityEngine_UIElements_IStyle_get_borderRightWidth() -> crate::UnityEngine::UIElements::StyleFloat = "UnityEngine.UIElements.IStyle.get_borderRightWidth";
            inst fn UnityEngine_UIElements_IStyle_get_borderTopColor() -> crate::UnityEngine::UIElements::StyleColor = "UnityEngine.UIElements.IStyle.get_borderTopColor";
            inst fn UnityEngine_UIElements_IStyle_get_borderTopLeftRadius() -> crate::UnityEngine::UIElements::StyleLength = "UnityEngine.UIElements.IStyle.get_borderTopLeftRadius";
            inst fn UnityEngine_UIElements_IStyle_get_borderTopRightRadius() -> crate::UnityEngine::UIElements::StyleLength = "UnityEngine.UIElements.IStyle.get_borderTopRightRadius";
            inst fn UnityEngine_UIElements_IStyle_get_borderTopWidth() -> crate::UnityEngine::UIElements::StyleFloat = "UnityEngine.UIElements.IStyle.get_borderTopWidth";
            inst fn UnityEngine_UIElements_IStyle_get_bottom() -> crate::UnityEngine::UIElements::StyleLength = "UnityEngine.UIElements.IStyle.get_bottom";
            inst fn UnityEngine_UIElements_IStyle_get_color() -> crate::UnityEngine::UIElements::StyleColor = "UnityEngine.UIElements.IStyle.get_color";
            inst fn UnityEngine_UIElements_IStyle_get_cursor() -> crate::UnityEngine::UIElements::StyleCursor = "UnityEngine.UIElements.IStyle.get_cursor";
            inst fn UnityEngine_UIElements_IStyle_get_display() -> crate::UnityEngine::UIElements::StyleEnum_1<crate::UnityEngine::UIElements::DisplayStyle> = "UnityEngine.UIElements.IStyle.get_display";
            inst fn UnityEngine_UIElements_IStyle_get_filter() -> crate::UnityEngine::UIElements::StyleList_1<crate::UnityEngine::UIElements::FilterFunction> = "UnityEngine.UIElements.IStyle.get_filter";
            inst fn UnityEngine_UIElements_IStyle_get_flexBasis() -> crate::UnityEngine::UIElements::StyleLength = "UnityEngine.UIElements.IStyle.get_flexBasis";
            inst fn UnityEngine_UIElements_IStyle_get_flexDirection() -> crate::UnityEngine::UIElements::StyleEnum_1<crate::UnityEngine::UIElements::FlexDirection> = "UnityEngine.UIElements.IStyle.get_flexDirection";
            inst fn UnityEngine_UIElements_IStyle_get_flexGrow() -> crate::UnityEngine::UIElements::StyleFloat = "UnityEngine.UIElements.IStyle.get_flexGrow";
            inst fn UnityEngine_UIElements_IStyle_get_flexShrink() -> crate::UnityEngine::UIElements::StyleFloat = "UnityEngine.UIElements.IStyle.get_flexShrink";
            inst fn UnityEngine_UIElements_IStyle_get_flexWrap() -> crate::UnityEngine::UIElements::StyleEnum_1<crate::UnityEngine::UIElements::Wrap> = "UnityEngine.UIElements.IStyle.get_flexWrap";
            inst fn UnityEngine_UIElements_IStyle_get_fontSize() -> crate::UnityEngine::UIElements::StyleLength = "UnityEngine.UIElements.IStyle.get_fontSize";
            inst fn UnityEngine_UIElements_IStyle_get_height() -> crate::UnityEngine::UIElements::StyleLength = "UnityEngine.UIElements.IStyle.get_height";
            inst fn UnityEngine_UIElements_IStyle_get_justifyContent() -> crate::UnityEngine::UIElements::StyleEnum_1<crate::UnityEngine::UIElements::Justify> = "UnityEngine.UIElements.IStyle.get_justifyContent";
            inst fn UnityEngine_UIElements_IStyle_get_left() -> crate::UnityEngine::UIElements::StyleLength = "UnityEngine.UIElements.IStyle.get_left";
            inst fn UnityEngine_UIElements_IStyle_get_letterSpacing() -> crate::UnityEngine::UIElements::StyleLength = "UnityEngine.UIElements.IStyle.get_letterSpacing";
            inst fn UnityEngine_UIElements_IStyle_get_marginBottom() -> crate::UnityEngine::UIElements::StyleLength = "UnityEngine.UIElements.IStyle.get_marginBottom";
            inst fn UnityEngine_UIElements_IStyle_get_marginLeft() -> crate::UnityEngine::UIElements::StyleLength = "UnityEngine.UIElements.IStyle.get_marginLeft";
            inst fn UnityEngine_UIElements_IStyle_get_marginRight() -> crate::UnityEngine::UIElements::StyleLength = "UnityEngine.UIElements.IStyle.get_marginRight";
            inst fn UnityEngine_UIElements_IStyle_get_marginTop() -> crate::UnityEngine::UIElements::StyleLength = "UnityEngine.UIElements.IStyle.get_marginTop";
            inst fn UnityEngine_UIElements_IStyle_get_maxHeight() -> crate::UnityEngine::UIElements::StyleLength = "UnityEngine.UIElements.IStyle.get_maxHeight";
            inst fn UnityEngine_UIElements_IStyle_get_maxWidth() -> crate::UnityEngine::UIElements::StyleLength = "UnityEngine.UIElements.IStyle.get_maxWidth";
            inst fn UnityEngine_UIElements_IStyle_get_minHeight() -> crate::UnityEngine::UIElements::StyleLength = "UnityEngine.UIElements.IStyle.get_minHeight";
            inst fn UnityEngine_UIElements_IStyle_get_minWidth() -> crate::UnityEngine::UIElements::StyleLength = "UnityEngine.UIElements.IStyle.get_minWidth";
            inst fn UnityEngine_UIElements_IStyle_get_opacity() -> crate::UnityEngine::UIElements::StyleFloat = "UnityEngine.UIElements.IStyle.get_opacity";
            inst fn UnityEngine_UIElements_IStyle_get_overflow() -> crate::UnityEngine::UIElements::StyleEnum_1<crate::UnityEngine::UIElements::Overflow> = "UnityEngine.UIElements.IStyle.get_overflow";
            inst fn UnityEngine_UIElements_IStyle_get_paddingBottom() -> crate::UnityEngine::UIElements::StyleLength = "UnityEngine.UIElements.IStyle.get_paddingBottom";
            inst fn UnityEngine_UIElements_IStyle_get_paddingLeft() -> crate::UnityEngine::UIElements::StyleLength = "UnityEngine.UIElements.IStyle.get_paddingLeft";
            inst fn UnityEngine_UIElements_IStyle_get_paddingRight() -> crate::UnityEngine::UIElements::StyleLength = "UnityEngine.UIElements.IStyle.get_paddingRight";
            inst fn UnityEngine_UIElements_IStyle_get_paddingTop() -> crate::UnityEngine::UIElements::StyleLength = "UnityEngine.UIElements.IStyle.get_paddingTop";
            inst fn UnityEngine_UIElements_IStyle_get_position() -> crate::UnityEngine::UIElements::StyleEnum_1<crate::UnityEngine::UIElements::Position> = "UnityEngine.UIElements.IStyle.get_position";
            inst fn UnityEngine_UIElements_IStyle_get_right() -> crate::UnityEngine::UIElements::StyleLength = "UnityEngine.UIElements.IStyle.get_right";
            inst fn UnityEngine_UIElements_IStyle_get_rotate() -> crate::UnityEngine::UIElements::StyleRotate = "UnityEngine.UIElements.IStyle.get_rotate";
            inst fn UnityEngine_UIElements_IStyle_get_scale() -> crate::UnityEngine::UIElements::StyleScale = "UnityEngine.UIElements.IStyle.get_scale";
            inst fn UnityEngine_UIElements_IStyle_get_textOverflow() -> crate::UnityEngine::UIElements::StyleEnum_1<crate::UnityEngine::UIElements::TextOverflow> = "UnityEngine.UIElements.IStyle.get_textOverflow";
            inst fn UnityEngine_UIElements_IStyle_get_textShadow() -> crate::UnityEngine::UIElements::StyleTextShadow = "UnityEngine.UIElements.IStyle.get_textShadow";
            inst fn UnityEngine_UIElements_IStyle_get_top() -> crate::UnityEngine::UIElements::StyleLength = "UnityEngine.UIElements.IStyle.get_top";
            inst fn UnityEngine_UIElements_IStyle_get_transformOrigin() -> crate::UnityEngine::UIElements::StyleTransformOrigin = "UnityEngine.UIElements.IStyle.get_transformOrigin";
            inst fn UnityEngine_UIElements_IStyle_get_transitionDelay() -> crate::UnityEngine::UIElements::StyleList_1<crate::UnityEngine::UIElements::TimeValue> = "UnityEngine.UIElements.IStyle.get_transitionDelay";
            inst fn UnityEngine_UIElements_IStyle_get_transitionDuration() -> crate::UnityEngine::UIElements::StyleList_1<crate::UnityEngine::UIElements::TimeValue> = "UnityEngine.UIElements.IStyle.get_transitionDuration";
            inst fn UnityEngine_UIElements_IStyle_get_transitionProperty() -> crate::UnityEngine::UIElements::StyleList_1<crate::UnityEngine::UIElements::StylePropertyName> = "UnityEngine.UIElements.IStyle.get_transitionProperty";
            inst fn UnityEngine_UIElements_IStyle_get_transitionTimingFunction() -> crate::UnityEngine::UIElements::StyleList_1<crate::UnityEngine::UIElements::EasingFunction> = "UnityEngine.UIElements.IStyle.get_transitionTimingFunction";
            inst fn UnityEngine_UIElements_IStyle_get_translate() -> crate::UnityEngine::UIElements::StyleTranslate = "UnityEngine.UIElements.IStyle.get_translate";
            inst fn UnityEngine_UIElements_IStyle_get_unityBackgroundImageTintColor() -> crate::UnityEngine::UIElements::StyleColor = "UnityEngine.UIElements.IStyle.get_unityBackgroundImageTintColor";
            inst fn UnityEngine_UIElements_IStyle_get_unityEditorTextRenderingMode() -> crate::UnityEngine::UIElements::StyleEnum_1<crate::UnityEngine::UIElements::EditorTextRenderingMode> = "UnityEngine.UIElements.IStyle.get_unityEditorTextRenderingMode";
            inst fn UnityEngine_UIElements_IStyle_get_unityFont() -> crate::UnityEngine::UIElements::StyleFont = "UnityEngine.UIElements.IStyle.get_unityFont";
            inst fn UnityEngine_UIElements_IStyle_get_unityFontDefinition() -> crate::UnityEngine::UIElements::StyleFontDefinition = "UnityEngine.UIElements.IStyle.get_unityFontDefinition";
            inst fn UnityEngine_UIElements_IStyle_get_unityFontStyleAndWeight() -> crate::UnityEngine::UIElements::StyleEnum_1<crate::UnityEngine::FontStyle> = "UnityEngine.UIElements.IStyle.get_unityFontStyleAndWeight";
            inst fn UnityEngine_UIElements_IStyle_get_unityMaterial() -> crate::UnityEngine::UIElements::StyleMaterialDefinition = "UnityEngine.UIElements.IStyle.get_unityMaterial";
            inst fn UnityEngine_UIElements_IStyle_get_unityOverflowClipBox() -> crate::UnityEngine::UIElements::StyleEnum_1<crate::UnityEngine::UIElements::OverflowClipBox> = "UnityEngine.UIElements.IStyle.get_unityOverflowClipBox";
            inst fn UnityEngine_UIElements_IStyle_get_unityParagraphSpacing() -> crate::UnityEngine::UIElements::StyleLength = "UnityEngine.UIElements.IStyle.get_unityParagraphSpacing";
            inst fn UnityEngine_UIElements_IStyle_get_unitySliceBottom() -> crate::UnityEngine::UIElements::StyleInt = "UnityEngine.UIElements.IStyle.get_unitySliceBottom";
            inst fn UnityEngine_UIElements_IStyle_get_unitySliceLeft() -> crate::UnityEngine::UIElements::StyleInt = "UnityEngine.UIElements.IStyle.get_unitySliceLeft";
            inst fn UnityEngine_UIElements_IStyle_get_unitySliceRight() -> crate::UnityEngine::UIElements::StyleInt = "UnityEngine.UIElements.IStyle.get_unitySliceRight";
            inst fn UnityEngine_UIElements_IStyle_get_unitySliceScale() -> crate::UnityEngine::UIElements::StyleFloat = "UnityEngine.UIElements.IStyle.get_unitySliceScale";
            inst fn UnityEngine_UIElements_IStyle_get_unitySliceTop() -> crate::UnityEngine::UIElements::StyleInt = "UnityEngine.UIElements.IStyle.get_unitySliceTop";
            inst fn UnityEngine_UIElements_IStyle_get_unitySliceType() -> crate::UnityEngine::UIElements::StyleEnum_1<crate::UnityEngine::UIElements::SliceType> = "UnityEngine.UIElements.IStyle.get_unitySliceType";
            inst fn UnityEngine_UIElements_IStyle_get_unityTextAlign() -> crate::UnityEngine::UIElements::StyleEnum_1<crate::UnityEngine::TextAnchor> = "UnityEngine.UIElements.IStyle.get_unityTextAlign";
            inst fn UnityEngine_UIElements_IStyle_get_unityTextAutoSize() -> crate::UnityEngine::UIElements::StyleTextAutoSize = "UnityEngine.UIElements.IStyle.get_unityTextAutoSize";
            inst fn UnityEngine_UIElements_IStyle_get_unityTextGenerator() -> crate::UnityEngine::UIElements::StyleEnum_1<crate::UnityEngine::TextGeneratorType> = "UnityEngine.UIElements.IStyle.get_unityTextGenerator";
            inst fn UnityEngine_UIElements_IStyle_get_unityTextOutlineColor() -> crate::UnityEngine::UIElements::StyleColor = "UnityEngine.UIElements.IStyle.get_unityTextOutlineColor";
            inst fn UnityEngine_UIElements_IStyle_get_unityTextOutlineWidth() -> crate::UnityEngine::UIElements::StyleFloat = "UnityEngine.UIElements.IStyle.get_unityTextOutlineWidth";
            inst fn UnityEngine_UIElements_IStyle_get_unityTextOverflowPosition() -> crate::UnityEngine::UIElements::StyleEnum_1<crate::UnityEngine::UIElements::TextOverflowPosition> = "UnityEngine.UIElements.IStyle.get_unityTextOverflowPosition";
            inst fn UnityEngine_UIElements_IStyle_get_visibility() -> crate::UnityEngine::UIElements::StyleEnum_1<crate::UnityEngine::UIElements::Visibility> = "UnityEngine.UIElements.IStyle.get_visibility";
            inst fn UnityEngine_UIElements_IStyle_get_whiteSpace() -> crate::UnityEngine::UIElements::StyleEnum_1<crate::UnityEngine::UIElements::WhiteSpace> = "UnityEngine.UIElements.IStyle.get_whiteSpace";
            inst fn UnityEngine_UIElements_IStyle_get_width() -> crate::UnityEngine::UIElements::StyleLength = "UnityEngine.UIElements.IStyle.get_width";
            inst fn UnityEngine_UIElements_IStyle_get_wordSpacing() -> crate::UnityEngine::UIElements::StyleLength = "UnityEngine.UIElements.IStyle.get_wordSpacing";
            inst fn UnityEngine_UIElements_IStyle_set_alignContent(value: crate::UnityEngine::UIElements::StyleEnum_1<crate::UnityEngine::UIElements::Align>) = "UnityEngine.UIElements.IStyle.set_alignContent";
            inst fn UnityEngine_UIElements_IStyle_set_alignItems(value: crate::UnityEngine::UIElements::StyleEnum_1<crate::UnityEngine::UIElements::Align>) = "UnityEngine.UIElements.IStyle.set_alignItems";
            inst fn UnityEngine_UIElements_IStyle_set_alignSelf(value: crate::UnityEngine::UIElements::StyleEnum_1<crate::UnityEngine::UIElements::Align>) = "UnityEngine.UIElements.IStyle.set_alignSelf";
            inst fn UnityEngine_UIElements_IStyle_set_aspectRatio(value: crate::UnityEngine::UIElements::StyleRatio) = "UnityEngine.UIElements.IStyle.set_aspectRatio";
            inst fn UnityEngine_UIElements_IStyle_set_backgroundColor(value: crate::UnityEngine::UIElements::StyleColor) = "UnityEngine.UIElements.IStyle.set_backgroundColor";
            inst fn UnityEngine_UIElements_IStyle_set_backgroundImage(value: crate::UnityEngine::UIElements::StyleBackground) = "UnityEngine.UIElements.IStyle.set_backgroundImage";
            inst fn UnityEngine_UIElements_IStyle_set_backgroundPositionX(value: crate::UnityEngine::UIElements::StyleBackgroundPosition) = "UnityEngine.UIElements.IStyle.set_backgroundPositionX";
            inst fn UnityEngine_UIElements_IStyle_set_backgroundPositionY(value: crate::UnityEngine::UIElements::StyleBackgroundPosition) = "UnityEngine.UIElements.IStyle.set_backgroundPositionY";
            inst fn UnityEngine_UIElements_IStyle_set_backgroundRepeat(value: crate::UnityEngine::UIElements::StyleBackgroundRepeat) = "UnityEngine.UIElements.IStyle.set_backgroundRepeat";
            inst fn UnityEngine_UIElements_IStyle_set_backgroundSize(value: crate::UnityEngine::UIElements::StyleBackgroundSize) = "UnityEngine.UIElements.IStyle.set_backgroundSize";
            inst fn UnityEngine_UIElements_IStyle_set_borderBottomColor(value: crate::UnityEngine::UIElements::StyleColor) = "UnityEngine.UIElements.IStyle.set_borderBottomColor";
            inst fn UnityEngine_UIElements_IStyle_set_borderBottomLeftRadius(value: crate::UnityEngine::UIElements::StyleLength) = "UnityEngine.UIElements.IStyle.set_borderBottomLeftRadius";
            inst fn UnityEngine_UIElements_IStyle_set_borderBottomRightRadius(value: crate::UnityEngine::UIElements::StyleLength) = "UnityEngine.UIElements.IStyle.set_borderBottomRightRadius";
            inst fn UnityEngine_UIElements_IStyle_set_borderBottomWidth(value: crate::UnityEngine::UIElements::StyleFloat) = "UnityEngine.UIElements.IStyle.set_borderBottomWidth";
            inst fn UnityEngine_UIElements_IStyle_set_borderLeftColor(value: crate::UnityEngine::UIElements::StyleColor) = "UnityEngine.UIElements.IStyle.set_borderLeftColor";
            inst fn UnityEngine_UIElements_IStyle_set_borderLeftWidth(value: crate::UnityEngine::UIElements::StyleFloat) = "UnityEngine.UIElements.IStyle.set_borderLeftWidth";
            inst fn UnityEngine_UIElements_IStyle_set_borderRightColor(value: crate::UnityEngine::UIElements::StyleColor) = "UnityEngine.UIElements.IStyle.set_borderRightColor";
            inst fn UnityEngine_UIElements_IStyle_set_borderRightWidth(value: crate::UnityEngine::UIElements::StyleFloat) = "UnityEngine.UIElements.IStyle.set_borderRightWidth";
            inst fn UnityEngine_UIElements_IStyle_set_borderTopColor(value: crate::UnityEngine::UIElements::StyleColor) = "UnityEngine.UIElements.IStyle.set_borderTopColor";
            inst fn UnityEngine_UIElements_IStyle_set_borderTopLeftRadius(value: crate::UnityEngine::UIElements::StyleLength) = "UnityEngine.UIElements.IStyle.set_borderTopLeftRadius";
            inst fn UnityEngine_UIElements_IStyle_set_borderTopRightRadius(value: crate::UnityEngine::UIElements::StyleLength) = "UnityEngine.UIElements.IStyle.set_borderTopRightRadius";
            inst fn UnityEngine_UIElements_IStyle_set_borderTopWidth(value: crate::UnityEngine::UIElements::StyleFloat) = "UnityEngine.UIElements.IStyle.set_borderTopWidth";
            inst fn UnityEngine_UIElements_IStyle_set_bottom(value: crate::UnityEngine::UIElements::StyleLength) = "UnityEngine.UIElements.IStyle.set_bottom";
            inst fn UnityEngine_UIElements_IStyle_set_color(value: crate::UnityEngine::UIElements::StyleColor) = "UnityEngine.UIElements.IStyle.set_color";
            inst fn UnityEngine_UIElements_IStyle_set_cursor(value: crate::UnityEngine::UIElements::StyleCursor) = "UnityEngine.UIElements.IStyle.set_cursor";
            inst fn UnityEngine_UIElements_IStyle_set_display(value: crate::UnityEngine::UIElements::StyleEnum_1<crate::UnityEngine::UIElements::DisplayStyle>) = "UnityEngine.UIElements.IStyle.set_display";
            inst fn UnityEngine_UIElements_IStyle_set_filter(value: crate::UnityEngine::UIElements::StyleList_1<crate::UnityEngine::UIElements::FilterFunction>) = "UnityEngine.UIElements.IStyle.set_filter";
            inst fn UnityEngine_UIElements_IStyle_set_flexBasis(value: crate::UnityEngine::UIElements::StyleLength) = "UnityEngine.UIElements.IStyle.set_flexBasis";
            inst fn UnityEngine_UIElements_IStyle_set_flexDirection(value: crate::UnityEngine::UIElements::StyleEnum_1<crate::UnityEngine::UIElements::FlexDirection>) = "UnityEngine.UIElements.IStyle.set_flexDirection";
            inst fn UnityEngine_UIElements_IStyle_set_flexGrow(value: crate::UnityEngine::UIElements::StyleFloat) = "UnityEngine.UIElements.IStyle.set_flexGrow";
            inst fn UnityEngine_UIElements_IStyle_set_flexShrink(value: crate::UnityEngine::UIElements::StyleFloat) = "UnityEngine.UIElements.IStyle.set_flexShrink";
            inst fn UnityEngine_UIElements_IStyle_set_flexWrap(value: crate::UnityEngine::UIElements::StyleEnum_1<crate::UnityEngine::UIElements::Wrap>) = "UnityEngine.UIElements.IStyle.set_flexWrap";
            inst fn UnityEngine_UIElements_IStyle_set_fontSize(value: crate::UnityEngine::UIElements::StyleLength) = "UnityEngine.UIElements.IStyle.set_fontSize";
            inst fn UnityEngine_UIElements_IStyle_set_height(value: crate::UnityEngine::UIElements::StyleLength) = "UnityEngine.UIElements.IStyle.set_height";
            inst fn UnityEngine_UIElements_IStyle_set_justifyContent(value: crate::UnityEngine::UIElements::StyleEnum_1<crate::UnityEngine::UIElements::Justify>) = "UnityEngine.UIElements.IStyle.set_justifyContent";
            inst fn UnityEngine_UIElements_IStyle_set_left(value: crate::UnityEngine::UIElements::StyleLength) = "UnityEngine.UIElements.IStyle.set_left";
            inst fn UnityEngine_UIElements_IStyle_set_letterSpacing(value: crate::UnityEngine::UIElements::StyleLength) = "UnityEngine.UIElements.IStyle.set_letterSpacing";
            inst fn UnityEngine_UIElements_IStyle_set_marginBottom(value: crate::UnityEngine::UIElements::StyleLength) = "UnityEngine.UIElements.IStyle.set_marginBottom";
            inst fn UnityEngine_UIElements_IStyle_set_marginLeft(value: crate::UnityEngine::UIElements::StyleLength) = "UnityEngine.UIElements.IStyle.set_marginLeft";
            inst fn UnityEngine_UIElements_IStyle_set_marginRight(value: crate::UnityEngine::UIElements::StyleLength) = "UnityEngine.UIElements.IStyle.set_marginRight";
            inst fn UnityEngine_UIElements_IStyle_set_marginTop(value: crate::UnityEngine::UIElements::StyleLength) = "UnityEngine.UIElements.IStyle.set_marginTop";
            inst fn UnityEngine_UIElements_IStyle_set_maxHeight(value: crate::UnityEngine::UIElements::StyleLength) = "UnityEngine.UIElements.IStyle.set_maxHeight";
            inst fn UnityEngine_UIElements_IStyle_set_maxWidth(value: crate::UnityEngine::UIElements::StyleLength) = "UnityEngine.UIElements.IStyle.set_maxWidth";
            inst fn UnityEngine_UIElements_IStyle_set_minHeight(value: crate::UnityEngine::UIElements::StyleLength) = "UnityEngine.UIElements.IStyle.set_minHeight";
            inst fn UnityEngine_UIElements_IStyle_set_minWidth(value: crate::UnityEngine::UIElements::StyleLength) = "UnityEngine.UIElements.IStyle.set_minWidth";
            inst fn UnityEngine_UIElements_IStyle_set_opacity(value: crate::UnityEngine::UIElements::StyleFloat) = "UnityEngine.UIElements.IStyle.set_opacity";
            inst fn UnityEngine_UIElements_IStyle_set_overflow(value: crate::UnityEngine::UIElements::StyleEnum_1<crate::UnityEngine::UIElements::Overflow>) = "UnityEngine.UIElements.IStyle.set_overflow";
            inst fn UnityEngine_UIElements_IStyle_set_paddingBottom(value: crate::UnityEngine::UIElements::StyleLength) = "UnityEngine.UIElements.IStyle.set_paddingBottom";
            inst fn UnityEngine_UIElements_IStyle_set_paddingLeft(value: crate::UnityEngine::UIElements::StyleLength) = "UnityEngine.UIElements.IStyle.set_paddingLeft";
            inst fn UnityEngine_UIElements_IStyle_set_paddingRight(value: crate::UnityEngine::UIElements::StyleLength) = "UnityEngine.UIElements.IStyle.set_paddingRight";
            inst fn UnityEngine_UIElements_IStyle_set_paddingTop(value: crate::UnityEngine::UIElements::StyleLength) = "UnityEngine.UIElements.IStyle.set_paddingTop";
            inst fn UnityEngine_UIElements_IStyle_set_position(value: crate::UnityEngine::UIElements::StyleEnum_1<crate::UnityEngine::UIElements::Position>) = "UnityEngine.UIElements.IStyle.set_position";
            inst fn UnityEngine_UIElements_IStyle_set_right(value: crate::UnityEngine::UIElements::StyleLength) = "UnityEngine.UIElements.IStyle.set_right";
            inst fn UnityEngine_UIElements_IStyle_set_rotate(value: crate::UnityEngine::UIElements::StyleRotate) = "UnityEngine.UIElements.IStyle.set_rotate";
            inst fn UnityEngine_UIElements_IStyle_set_scale(value: crate::UnityEngine::UIElements::StyleScale) = "UnityEngine.UIElements.IStyle.set_scale";
            inst fn UnityEngine_UIElements_IStyle_set_textOverflow(value: crate::UnityEngine::UIElements::StyleEnum_1<crate::UnityEngine::UIElements::TextOverflow>) = "UnityEngine.UIElements.IStyle.set_textOverflow";
            inst fn UnityEngine_UIElements_IStyle_set_textShadow(value: crate::UnityEngine::UIElements::StyleTextShadow) = "UnityEngine.UIElements.IStyle.set_textShadow";
            inst fn UnityEngine_UIElements_IStyle_set_top(value: crate::UnityEngine::UIElements::StyleLength) = "UnityEngine.UIElements.IStyle.set_top";
            inst fn UnityEngine_UIElements_IStyle_set_transformOrigin(value: crate::UnityEngine::UIElements::StyleTransformOrigin) = "UnityEngine.UIElements.IStyle.set_transformOrigin";
            inst fn UnityEngine_UIElements_IStyle_set_transitionDelay(value: crate::UnityEngine::UIElements::StyleList_1<crate::UnityEngine::UIElements::TimeValue>) = "UnityEngine.UIElements.IStyle.set_transitionDelay";
            inst fn UnityEngine_UIElements_IStyle_set_transitionDuration(value: crate::UnityEngine::UIElements::StyleList_1<crate::UnityEngine::UIElements::TimeValue>) = "UnityEngine.UIElements.IStyle.set_transitionDuration";
            inst fn UnityEngine_UIElements_IStyle_set_transitionProperty(value: crate::UnityEngine::UIElements::StyleList_1<crate::UnityEngine::UIElements::StylePropertyName>) = "UnityEngine.UIElements.IStyle.set_transitionProperty";
            inst fn UnityEngine_UIElements_IStyle_set_transitionTimingFunction(value: crate::UnityEngine::UIElements::StyleList_1<crate::UnityEngine::UIElements::EasingFunction>) = "UnityEngine.UIElements.IStyle.set_transitionTimingFunction";
            inst fn UnityEngine_UIElements_IStyle_set_translate(value: crate::UnityEngine::UIElements::StyleTranslate) = "UnityEngine.UIElements.IStyle.set_translate";
            inst fn UnityEngine_UIElements_IStyle_set_unityBackgroundImageTintColor(value: crate::UnityEngine::UIElements::StyleColor) = "UnityEngine.UIElements.IStyle.set_unityBackgroundImageTintColor";
            inst fn UnityEngine_UIElements_IStyle_set_unityEditorTextRenderingMode(value: crate::UnityEngine::UIElements::StyleEnum_1<crate::UnityEngine::UIElements::EditorTextRenderingMode>) = "UnityEngine.UIElements.IStyle.set_unityEditorTextRenderingMode";
            inst fn UnityEngine_UIElements_IStyle_set_unityFont(value: crate::UnityEngine::UIElements::StyleFont) = "UnityEngine.UIElements.IStyle.set_unityFont";
            inst fn UnityEngine_UIElements_IStyle_set_unityFontDefinition(value: crate::UnityEngine::UIElements::StyleFontDefinition) = "UnityEngine.UIElements.IStyle.set_unityFontDefinition";
            inst fn UnityEngine_UIElements_IStyle_set_unityFontStyleAndWeight(value: crate::UnityEngine::UIElements::StyleEnum_1<crate::UnityEngine::FontStyle>) = "UnityEngine.UIElements.IStyle.set_unityFontStyleAndWeight";
            inst fn UnityEngine_UIElements_IStyle_set_unityMaterial(value: crate::UnityEngine::UIElements::StyleMaterialDefinition) = "UnityEngine.UIElements.IStyle.set_unityMaterial";
            inst fn UnityEngine_UIElements_IStyle_set_unityOverflowClipBox(value: crate::UnityEngine::UIElements::StyleEnum_1<crate::UnityEngine::UIElements::OverflowClipBox>) = "UnityEngine.UIElements.IStyle.set_unityOverflowClipBox";
            inst fn UnityEngine_UIElements_IStyle_set_unityParagraphSpacing(value: crate::UnityEngine::UIElements::StyleLength) = "UnityEngine.UIElements.IStyle.set_unityParagraphSpacing";
            inst fn UnityEngine_UIElements_IStyle_set_unitySliceBottom(value: crate::UnityEngine::UIElements::StyleInt) = "UnityEngine.UIElements.IStyle.set_unitySliceBottom";
            inst fn UnityEngine_UIElements_IStyle_set_unitySliceLeft(value: crate::UnityEngine::UIElements::StyleInt) = "UnityEngine.UIElements.IStyle.set_unitySliceLeft";
            inst fn UnityEngine_UIElements_IStyle_set_unitySliceRight(value: crate::UnityEngine::UIElements::StyleInt) = "UnityEngine.UIElements.IStyle.set_unitySliceRight";
            inst fn UnityEngine_UIElements_IStyle_set_unitySliceScale(value: crate::UnityEngine::UIElements::StyleFloat) = "UnityEngine.UIElements.IStyle.set_unitySliceScale";
            inst fn UnityEngine_UIElements_IStyle_set_unitySliceTop(value: crate::UnityEngine::UIElements::StyleInt) = "UnityEngine.UIElements.IStyle.set_unitySliceTop";
            inst fn UnityEngine_UIElements_IStyle_set_unitySliceType(value: crate::UnityEngine::UIElements::StyleEnum_1<crate::UnityEngine::UIElements::SliceType>) = "UnityEngine.UIElements.IStyle.set_unitySliceType";
            inst fn UnityEngine_UIElements_IStyle_set_unityTextAlign(value: crate::UnityEngine::UIElements::StyleEnum_1<crate::UnityEngine::TextAnchor>) = "UnityEngine.UIElements.IStyle.set_unityTextAlign";
            inst fn UnityEngine_UIElements_IStyle_set_unityTextAutoSize(value: crate::UnityEngine::UIElements::StyleTextAutoSize) = "UnityEngine.UIElements.IStyle.set_unityTextAutoSize";
            inst fn UnityEngine_UIElements_IStyle_set_unityTextGenerator(value: crate::UnityEngine::UIElements::StyleEnum_1<crate::UnityEngine::TextGeneratorType>) = "UnityEngine.UIElements.IStyle.set_unityTextGenerator";
            inst fn UnityEngine_UIElements_IStyle_set_unityTextOutlineColor(value: crate::UnityEngine::UIElements::StyleColor) = "UnityEngine.UIElements.IStyle.set_unityTextOutlineColor";
            inst fn UnityEngine_UIElements_IStyle_set_unityTextOutlineWidth(value: crate::UnityEngine::UIElements::StyleFloat) = "UnityEngine.UIElements.IStyle.set_unityTextOutlineWidth";
            inst fn UnityEngine_UIElements_IStyle_set_unityTextOverflowPosition(value: crate::UnityEngine::UIElements::StyleEnum_1<crate::UnityEngine::UIElements::TextOverflowPosition>) = "UnityEngine.UIElements.IStyle.set_unityTextOverflowPosition";
            inst fn UnityEngine_UIElements_IStyle_set_visibility(value: crate::UnityEngine::UIElements::StyleEnum_1<crate::UnityEngine::UIElements::Visibility>) = "UnityEngine.UIElements.IStyle.set_visibility";
            inst fn UnityEngine_UIElements_IStyle_set_whiteSpace(value: crate::UnityEngine::UIElements::StyleEnum_1<crate::UnityEngine::UIElements::WhiteSpace>) = "UnityEngine.UIElements.IStyle.set_whiteSpace";
            inst fn UnityEngine_UIElements_IStyle_set_width(value: crate::UnityEngine::UIElements::StyleLength) = "UnityEngine.UIElements.IStyle.set_width";
            inst fn UnityEngine_UIElements_IStyle_set_wordSpacing(value: crate::UnityEngine::UIElements::StyleLength) = "UnityEngine.UIElements.IStyle.set_wordSpacing";
            inst fn _ctor(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>) = ".ctor";
            inst fn get_ve() -> __il::Gc<crate::UnityEngine::UIElements::VisualElement>;
            inst fn set_ve(value: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+InlineStyleAccess+InlineRule")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "InlineStyleAccess/InlineRule", feature = "UnityEngine+UIElements+InlineStyleAccess+InlineRule")]
    struct InlineStyleAccess_InlineRule {
        fields {
            pub sheet: __il::Gc<crate::UnityEngine::UIElements::StyleSheet>,
            pub rule: __il::Gc<crate::UnityEngine::UIElements::StyleRule>,
        }
    }
}
