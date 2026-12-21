use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+ComputedStyle")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "ComputedStyle", feature = "UnityEngine+UIElements+ComputedStyle")]
    struct ComputedStyle {
        fields {
            pub inheritedData: crate::UnityEngine::UIElements::StyleDataRef_1<crate::UnityEngine::UIElements::InheritedData>,
            pub layoutData: crate::UnityEngine::UIElements::StyleDataRef_1<crate::UnityEngine::UIElements::LayoutData>,
            pub rareData: crate::UnityEngine::UIElements::StyleDataRef_1<crate::UnityEngine::UIElements::RareData>,
            pub transformData: crate::UnityEngine::UIElements::StyleDataRef_1<crate::UnityEngine::UIElements::TransformData>,
            pub transitionData: crate::UnityEngine::UIElements::StyleDataRef_1<crate::UnityEngine::UIElements::TransitionData>,
            pub visualData: crate::UnityEngine::UIElements::StyleDataRef_1<crate::UnityEngine::UIElements::VisualData>,
            pub customProperties: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, crate::UnityEngine::UIElements::StyleSheets::StylePropertyValue>>,
            pub matchingRulesHash: i64,
            pub dpiScaling: f32,
            pub computedTransitions: __il::Gc<__il::Il2CppArray<crate::UnityEngine::UIElements::ComputedTransitionProperty>>,
        }
        methods {
            inst fn Acquire() -> crate::UnityEngine::UIElements::ComputedStyle;
            inst fn ApplyAllPropertyInitial();
            inst fn ApplyCustomStyleProperty(reader: __il::Gc<crate::UnityEngine::UIElements::StyleSheets::StylePropertyReader>);
            inst fn ApplyFromComputedStyle(id: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId, other: __il::ByRefMut<crate::UnityEngine::UIElements::ComputedStyle>);
            inst fn ApplyGlobalKeyword_StylePropertyId_StyleKeyword_ByRefMut1(id: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId, keyword: crate::UnityEngine::UIElements::StyleKeyword, parentStyle: __il::ByRefMut<crate::UnityEngine::UIElements::ComputedStyle>) -> bool = "ApplyGlobalKeyword";
            inst fn ApplyGlobalKeyword_StylePropertyReader_ByRefMut0(reader: __il::Gc<crate::UnityEngine::UIElements::StyleSheets::StylePropertyReader>, parentStyle: __il::ByRefMut<crate::UnityEngine::UIElements::ComputedStyle>) -> bool = "ApplyGlobalKeyword";
            inst fn ApplyInitialValue_StylePropertyId1(id: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId) = "ApplyInitialValue";
            inst fn ApplyInitialValue_StylePropertyReader0(reader: __il::Gc<crate::UnityEngine::UIElements::StyleSheets::StylePropertyReader>) = "ApplyInitialValue";
            inst fn ApplyProperties(reader: __il::Gc<crate::UnityEngine::UIElements::StyleSheets::StylePropertyReader>, parentStyle: __il::ByRefMut<crate::UnityEngine::UIElements::ComputedStyle>);
            inst fn ApplyPropertyAnimation_Background7(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, id: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId, newValue: crate::UnityEngine::UIElements::Background) = "ApplyPropertyAnimation";
            inst fn ApplyPropertyAnimation_BackgroundPosition3(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, id: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId, newValue: crate::UnityEngine::UIElements::BackgroundPosition) = "ApplyPropertyAnimation";
            inst fn ApplyPropertyAnimation_BackgroundRepeat4(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, id: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId, newValue: crate::UnityEngine::UIElements::BackgroundRepeat) = "ApplyPropertyAnimation";
            inst fn ApplyPropertyAnimation_BackgroundSize5(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, id: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId, newValue: crate::UnityEngine::UIElements::BackgroundSize) = "ApplyPropertyAnimation";
            inst fn ApplyPropertyAnimation_Color6(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, id: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId, newValue: crate::UnityEngine::Color) = "ApplyPropertyAnimation";
            inst fn ApplyPropertyAnimation_Font9(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, id: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId, newValue: __il::Gc<crate::UnityEngine::Font>) = "ApplyPropertyAnimation";
            inst fn ApplyPropertyAnimation_FontDefinition10(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, id: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId, newValue: crate::UnityEngine::UIElements::FontDefinition) = "ApplyPropertyAnimation";
            inst fn ApplyPropertyAnimation_Length0(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, id: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId, newValue: crate::UnityEngine::UIElements::Length) = "ApplyPropertyAnimation";
            inst fn ApplyPropertyAnimation_List_1_8(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, id: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId, newValue: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::FilterFunction>>) = "ApplyPropertyAnimation";
            inst fn ApplyPropertyAnimation_MaterialDefinition16(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, id: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId, newValue: crate::UnityEngine::UIElements::MaterialDefinition) = "ApplyPropertyAnimation";
            inst fn ApplyPropertyAnimation_Ratio17(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, id: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId, newValue: crate::UnityEngine::UIElements::Ratio) = "ApplyPropertyAnimation";
            inst fn ApplyPropertyAnimation_Rotate14(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, id: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId, newValue: crate::UnityEngine::UIElements::Rotate) = "ApplyPropertyAnimation";
            inst fn ApplyPropertyAnimation_Scale15(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, id: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId, newValue: crate::UnityEngine::UIElements::Scale) = "ApplyPropertyAnimation";
            inst fn ApplyPropertyAnimation_TextShadow11(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, id: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId, newValue: crate::UnityEngine::UIElements::TextShadow) = "ApplyPropertyAnimation";
            inst fn ApplyPropertyAnimation_TransformOrigin13(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, id: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId, newValue: crate::UnityEngine::UIElements::TransformOrigin) = "ApplyPropertyAnimation";
            inst fn ApplyPropertyAnimation_Translate12(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, id: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId, newValue: crate::UnityEngine::UIElements::Translate) = "ApplyPropertyAnimation";
            inst fn ApplyPropertyAnimation_f32_1(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, id: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId, newValue: f32) = "ApplyPropertyAnimation";
            inst fn ApplyPropertyAnimation_i32_2(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, id: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId, newValue: i32) = "ApplyPropertyAnimation";
            inst fn ApplyStyleBackgroundSize(backgroundSizeValue: crate::UnityEngine::UIElements::BackgroundSize);
            inst fn ApplyStyleCursor(cursor: crate::UnityEngine::UIElements::Cursor);
            inst fn ApplyStyleFilter(st: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::FilterFunction>>);
            inst fn ApplyStyleRotate(rotateValue: crate::UnityEngine::UIElements::Rotate);
            inst fn ApplyStyleScale(scaleValue: crate::UnityEngine::UIElements::Scale);
            inst fn ApplyStyleTextAutoSize(st: crate::UnityEngine::UIElements::TextAutoSize);
            inst fn ApplyStyleTextShadow(st: crate::UnityEngine::UIElements::TextShadow);
            inst fn ApplyStyleTransformOrigin(st: crate::UnityEngine::UIElements::TransformOrigin);
            inst fn ApplyStyleTranslate(translateValue: crate::UnityEngine::UIElements::Translate);
            inst fn ApplyStyleValue(sv: crate::UnityEngine::UIElements::StyleSheets::StyleValue, parentStyle: __il::ByRefMut<crate::UnityEngine::UIElements::ComputedStyle>);
            inst fn ApplyStyleValueManaged(sv: crate::UnityEngine::UIElements::StyleSheets::StyleValueManaged, parentStyle: __il::ByRefMut<crate::UnityEngine::UIElements::ComputedStyle>);
            inst fn ApplyUnsetValue_StylePropertyId1(id: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId, parentStyle: __il::ByRefMut<crate::UnityEngine::UIElements::ComputedStyle>) = "ApplyUnsetValue";
            inst fn ApplyUnsetValue_StylePropertyReader0(reader: __il::Gc<crate::UnityEngine::UIElements::StyleSheets::StylePropertyReader>, parentStyle: __il::ByRefMut<crate::UnityEngine::UIElements::ComputedStyle>) = "ApplyUnsetValue";
            static fn AreListPropertiesEqual<T>(a: __il::Gc<crate::System::Collections::Generic::List_1<T>>, b: __il::Gc<crate::System::Collections::Generic::List_1<T>>) -> bool;
            static fn CompareChanges(x: __il::ByRefMut<crate::UnityEngine::UIElements::ComputedStyle>, y: __il::ByRefMut<crate::UnityEngine::UIElements::ComputedStyle>) -> crate::UnityEngine::UIElements::VersionChangeType;
            inst fn CopyFrom(other: __il::ByRefMut<crate::UnityEngine::UIElements::ComputedStyle>);
            static fn Create(parentStyle: __il::ByRefMut<crate::UnityEngine::UIElements::ComputedStyle>) -> crate::UnityEngine::UIElements::ComputedStyle;
            static fn CreateInitial() -> crate::UnityEngine::UIElements::ComputedStyle;
            inst fn FinalizeApply(parentStyle: __il::ByRefMut<crate::UnityEngine::UIElements::ComputedStyle>);
            inst fn Release();
            inst fn RemoveCustomStyleProperty(reader: __il::Gc<crate::UnityEngine::UIElements::StyleSheets::StylePropertyReader>);
            inst fn ResetComputedTransitions();
            static fn StartAnimation(element: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, id: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId, oldStyle: __il::ByRefMut<crate::UnityEngine::UIElements::ComputedStyle>, newStyle: __il::ByRefMut<crate::UnityEngine::UIElements::ComputedStyle>, durationMs: i32, delayMs: i32, easingCurve: __il::Gc<crate::System::Func_2<f32, f32>>) -> bool;
            static fn StartAnimationAllProperty(element: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, oldStyle: __il::ByRefMut<crate::UnityEngine::UIElements::ComputedStyle>, newStyle: __il::ByRefMut<crate::UnityEngine::UIElements::ComputedStyle>, durationMs: i32, delayMs: i32, easingCurve: __il::Gc<crate::System::Func_2<f32, f32>>) -> bool;
            static fn StartAnimationInline(element: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, id: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId, computedStyle: __il::ByRefMut<crate::UnityEngine::UIElements::ComputedStyle>, sv: crate::UnityEngine::UIElements::StyleSheets::StyleValue, durationMs: i32, delayMs: i32, easingCurve: __il::Gc<crate::System::Func_2<f32, f32>>) -> bool;
            static fn StartAnimationInlineBackgroundSize(element: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, computedStyle: __il::ByRefMut<crate::UnityEngine::UIElements::ComputedStyle>, backgroundSize: crate::UnityEngine::UIElements::StyleBackgroundSize, durationMs: i32, delayMs: i32, easingCurve: __il::Gc<crate::System::Func_2<f32, f32>>) -> bool;
            static fn StartAnimationInlineFilter(element: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, computedStyle: __il::ByRefMut<crate::UnityEngine::UIElements::ComputedStyle>, filter: crate::UnityEngine::UIElements::StyleList_1<crate::UnityEngine::UIElements::FilterFunction>, durationMs: i32, delayMs: i32, easingCurve: __il::Gc<crate::System::Func_2<f32, f32>>) -> bool;
            static fn StartAnimationInlineRotate(element: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, computedStyle: __il::ByRefMut<crate::UnityEngine::UIElements::ComputedStyle>, rotate: crate::UnityEngine::UIElements::StyleRotate, durationMs: i32, delayMs: i32, easingCurve: __il::Gc<crate::System::Func_2<f32, f32>>) -> bool;
            static fn StartAnimationInlineScale(element: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, computedStyle: __il::ByRefMut<crate::UnityEngine::UIElements::ComputedStyle>, scale: crate::UnityEngine::UIElements::StyleScale, durationMs: i32, delayMs: i32, easingCurve: __il::Gc<crate::System::Func_2<f32, f32>>) -> bool;
            static fn StartAnimationInlineTextShadow(element: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, computedStyle: __il::ByRefMut<crate::UnityEngine::UIElements::ComputedStyle>, textShadow: crate::UnityEngine::UIElements::StyleTextShadow, durationMs: i32, delayMs: i32, easingCurve: __il::Gc<crate::System::Func_2<f32, f32>>) -> bool;
            static fn StartAnimationInlineTransformOrigin(element: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, computedStyle: __il::ByRefMut<crate::UnityEngine::UIElements::ComputedStyle>, transformOrigin: crate::UnityEngine::UIElements::StyleTransformOrigin, durationMs: i32, delayMs: i32, easingCurve: __il::Gc<crate::System::Func_2<f32, f32>>) -> bool;
            static fn StartAnimationInlineTranslate(element: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, computedStyle: __il::ByRefMut<crate::UnityEngine::UIElements::ComputedStyle>, translate: crate::UnityEngine::UIElements::StyleTranslate, durationMs: i32, delayMs: i32, easingCurve: __il::Gc<crate::System::Func_2<f32, f32>>) -> bool;
            inst fn get_alignContent() -> crate::UnityEngine::UIElements::Align;
            inst fn get_alignItems() -> crate::UnityEngine::UIElements::Align;
            inst fn get_alignSelf() -> crate::UnityEngine::UIElements::Align;
            inst fn get_aspectRatio() -> crate::UnityEngine::UIElements::Ratio;
            inst fn get_backgroundColor() -> crate::UnityEngine::Color;
            inst fn get_backgroundImage() -> crate::UnityEngine::UIElements::Background;
            inst fn get_backgroundPositionX() -> crate::UnityEngine::UIElements::BackgroundPosition;
            inst fn get_backgroundPositionY() -> crate::UnityEngine::UIElements::BackgroundPosition;
            inst fn get_backgroundRepeat() -> crate::UnityEngine::UIElements::BackgroundRepeat;
            inst fn get_backgroundSize() -> crate::UnityEngine::UIElements::BackgroundSize;
            inst fn get_borderBottomColor() -> crate::UnityEngine::Color;
            inst fn get_borderBottomLeftRadius() -> crate::UnityEngine::UIElements::Length;
            inst fn get_borderBottomRightRadius() -> crate::UnityEngine::UIElements::Length;
            inst fn get_borderBottomWidth() -> f32;
            inst fn get_borderLeftColor() -> crate::UnityEngine::Color;
            inst fn get_borderLeftWidth() -> f32;
            inst fn get_borderRightColor() -> crate::UnityEngine::Color;
            inst fn get_borderRightWidth() -> f32;
            inst fn get_borderTopColor() -> crate::UnityEngine::Color;
            inst fn get_borderTopLeftRadius() -> crate::UnityEngine::UIElements::Length;
            inst fn get_borderTopRightRadius() -> crate::UnityEngine::UIElements::Length;
            inst fn get_borderTopWidth() -> f32;
            inst fn get_bottom() -> crate::UnityEngine::UIElements::Length;
            inst fn get_color() -> crate::UnityEngine::Color;
            inst fn get_cursor() -> crate::UnityEngine::UIElements::Cursor;
            inst fn get_customPropertiesCount() -> i32;
            inst fn get_display() -> crate::UnityEngine::UIElements::DisplayStyle;
            inst fn get_filter() -> __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::FilterFunction>>;
            inst fn get_flexBasis() -> crate::UnityEngine::UIElements::Length;
            inst fn get_flexDirection() -> crate::UnityEngine::UIElements::FlexDirection;
            inst fn get_flexGrow() -> f32;
            inst fn get_flexShrink() -> f32;
            inst fn get_flexWrap() -> crate::UnityEngine::UIElements::Wrap;
            inst fn get_fontSize() -> crate::UnityEngine::UIElements::Length;
            inst fn get_hasTransition() -> bool;
            inst fn get_height() -> crate::UnityEngine::UIElements::Length;
            inst fn get_justifyContent() -> crate::UnityEngine::UIElements::Justify;
            inst fn get_left() -> crate::UnityEngine::UIElements::Length;
            inst fn get_letterSpacing() -> crate::UnityEngine::UIElements::Length;
            inst fn get_marginBottom() -> crate::UnityEngine::UIElements::Length;
            inst fn get_marginLeft() -> crate::UnityEngine::UIElements::Length;
            inst fn get_marginRight() -> crate::UnityEngine::UIElements::Length;
            inst fn get_marginTop() -> crate::UnityEngine::UIElements::Length;
            inst fn get_maxHeight() -> crate::UnityEngine::UIElements::Length;
            inst fn get_maxWidth() -> crate::UnityEngine::UIElements::Length;
            inst fn get_minHeight() -> crate::UnityEngine::UIElements::Length;
            inst fn get_minWidth() -> crate::UnityEngine::UIElements::Length;
            inst fn get_opacity() -> f32;
            inst fn get_overflow() -> crate::UnityEngine::UIElements::OverflowInternal;
            inst fn get_paddingBottom() -> crate::UnityEngine::UIElements::Length;
            inst fn get_paddingLeft() -> crate::UnityEngine::UIElements::Length;
            inst fn get_paddingRight() -> crate::UnityEngine::UIElements::Length;
            inst fn get_paddingTop() -> crate::UnityEngine::UIElements::Length;
            inst fn get_position() -> crate::UnityEngine::UIElements::Position;
            inst fn get_right() -> crate::UnityEngine::UIElements::Length;
            inst fn get_rotate() -> crate::UnityEngine::UIElements::Rotate;
            inst fn get_scale() -> crate::UnityEngine::UIElements::Scale;
            inst fn get_textOverflow() -> crate::UnityEngine::UIElements::TextOverflow;
            inst fn get_textShadow() -> crate::UnityEngine::UIElements::TextShadow;
            inst fn get_top() -> crate::UnityEngine::UIElements::Length;
            inst fn get_transformOrigin() -> crate::UnityEngine::UIElements::TransformOrigin;
            inst fn get_transitionDelay() -> __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::TimeValue>>;
            inst fn get_transitionDuration() -> __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::TimeValue>>;
            inst fn get_transitionProperty() -> __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::StylePropertyName>>;
            inst fn get_transitionTimingFunction() -> __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::EasingFunction>>;
            inst fn get_translate() -> crate::UnityEngine::UIElements::Translate;
            inst fn get_unityBackgroundImageTintColor() -> crate::UnityEngine::Color;
            inst fn get_unityEditorTextRenderingMode() -> crate::UnityEngine::UIElements::EditorTextRenderingMode;
            inst fn get_unityFont() -> __il::Gc<crate::UnityEngine::Font>;
            inst fn get_unityFontDefinition() -> crate::UnityEngine::UIElements::FontDefinition;
            inst fn get_unityFontStyleAndWeight() -> crate::UnityEngine::FontStyle;
            inst fn get_unityMaterial() -> crate::UnityEngine::UIElements::MaterialDefinition;
            inst fn get_unityOverflowClipBox() -> crate::UnityEngine::UIElements::OverflowClipBox;
            inst fn get_unityParagraphSpacing() -> crate::UnityEngine::UIElements::Length;
            inst fn get_unitySliceBottom() -> i32;
            inst fn get_unitySliceLeft() -> i32;
            inst fn get_unitySliceRight() -> i32;
            inst fn get_unitySliceScale() -> f32;
            inst fn get_unitySliceTop() -> i32;
            inst fn get_unitySliceType() -> crate::UnityEngine::UIElements::SliceType;
            inst fn get_unityTextAlign() -> crate::UnityEngine::TextAnchor;
            inst fn get_unityTextAutoSize() -> crate::UnityEngine::UIElements::TextAutoSize;
            inst fn get_unityTextGenerator() -> crate::UnityEngine::TextGeneratorType;
            inst fn get_unityTextOutlineColor() -> crate::UnityEngine::Color;
            inst fn get_unityTextOutlineWidth() -> f32;
            inst fn get_unityTextOverflowPosition() -> crate::UnityEngine::UIElements::TextOverflowPosition;
            inst fn get_visibility() -> crate::UnityEngine::UIElements::Visibility;
            inst fn get_whiteSpace() -> crate::UnityEngine::UIElements::WhiteSpace;
            inst fn get_width() -> crate::UnityEngine::UIElements::Length;
            inst fn get_wordSpacing() -> crate::UnityEngine::UIElements::Length;
        }
    }
}
