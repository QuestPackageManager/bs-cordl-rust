use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+ResolvedStyleAccess")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "ResolvedStyleAccess", feature = "UnityEngine+UIElements+ResolvedStyleAccess")]
    class ResolvedStyleAccess: __il::Il2CppObject {
        implements {
            crate::UnityEngine::UIElements::IResolvedStyle,
        }
        fields {
            pub _ve_k__BackingField: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
        }
        methods {
            ctor fn New(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
            inst fn _ctor(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>) = ".ctor";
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
            inst fn get_borderBottomLeftRadius() -> f32;
            inst fn get_borderBottomRightRadius() -> f32;
            inst fn get_borderBottomWidth() -> f32;
            inst fn get_borderLeftColor() -> crate::UnityEngine::Color;
            inst fn get_borderLeftWidth() -> f32;
            inst fn get_borderRightColor() -> crate::UnityEngine::Color;
            inst fn get_borderRightWidth() -> f32;
            inst fn get_borderTopColor() -> crate::UnityEngine::Color;
            inst fn get_borderTopLeftRadius() -> f32;
            inst fn get_borderTopRightRadius() -> f32;
            inst fn get_borderTopWidth() -> f32;
            inst fn get_bottom() -> f32;
            inst fn get_color() -> crate::UnityEngine::Color;
            inst fn get_display() -> crate::UnityEngine::UIElements::DisplayStyle;
            inst fn get_filter() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::UnityEngine::UIElements::FilterFunction>>;
            inst fn get_flexBasis() -> crate::UnityEngine::UIElements::StyleFloat;
            inst fn get_flexDirection() -> crate::UnityEngine::UIElements::FlexDirection;
            inst fn get_flexGrow() -> f32;
            inst fn get_flexShrink() -> f32;
            inst fn get_flexWrap() -> crate::UnityEngine::UIElements::Wrap;
            inst fn get_fontSize() -> f32;
            inst fn get_height() -> f32;
            inst fn get_justifyContent() -> crate::UnityEngine::UIElements::Justify;
            inst fn get_left() -> f32;
            inst fn get_letterSpacing() -> f32;
            inst fn get_marginBottom() -> f32;
            inst fn get_marginLeft() -> f32;
            inst fn get_marginRight() -> f32;
            inst fn get_marginTop() -> f32;
            inst fn get_maxHeight() -> crate::UnityEngine::UIElements::StyleFloat;
            inst fn get_maxWidth() -> crate::UnityEngine::UIElements::StyleFloat;
            inst fn get_minHeight() -> crate::UnityEngine::UIElements::StyleFloat;
            inst fn get_minWidth() -> crate::UnityEngine::UIElements::StyleFloat;
            inst fn get_opacity() -> f32;
            inst fn get_paddingBottom() -> f32;
            inst fn get_paddingLeft() -> f32;
            inst fn get_paddingRight() -> f32;
            inst fn get_paddingTop() -> f32;
            inst fn get_position() -> crate::UnityEngine::UIElements::Position;
            inst fn get_right() -> f32;
            inst fn get_rotate() -> crate::UnityEngine::UIElements::Rotate;
            inst fn get_scale() -> crate::UnityEngine::UIElements::Scale;
            inst fn get_textOverflow() -> crate::UnityEngine::UIElements::TextOverflow;
            inst fn get_top() -> f32;
            inst fn get_transformOrigin() -> crate::UnityEngine::Vector3;
            inst fn get_transitionDelay() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::UnityEngine::UIElements::TimeValue>>;
            inst fn get_transitionDuration() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::UnityEngine::UIElements::TimeValue>>;
            inst fn get_transitionProperty() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::UnityEngine::UIElements::StylePropertyName>>;
            inst fn get_transitionTimingFunction() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::UnityEngine::UIElements::EasingFunction>>;
            inst fn get_translate() -> crate::UnityEngine::Vector3;
            inst fn get_unityBackgroundImageTintColor() -> crate::UnityEngine::Color;
            inst fn get_unityEditorTextRenderingMode() -> crate::UnityEngine::UIElements::EditorTextRenderingMode;
            inst fn get_unityFont() -> __il::Gc<crate::UnityEngine::Font>;
            inst fn get_unityFontDefinition() -> crate::UnityEngine::UIElements::FontDefinition;
            inst fn get_unityFontStyleAndWeight() -> crate::UnityEngine::FontStyle;
            inst fn get_unityMaterial() -> crate::UnityEngine::UIElements::MaterialDefinition;
            inst fn get_unityParagraphSpacing() -> f32;
            inst fn get_unitySliceBottom() -> i32;
            inst fn get_unitySliceLeft() -> i32;
            inst fn get_unitySliceRight() -> i32;
            inst fn get_unitySliceScale() -> f32;
            inst fn get_unitySliceTop() -> i32;
            inst fn get_unitySliceType() -> crate::UnityEngine::UIElements::SliceType;
            inst fn get_unityTextAlign() -> crate::UnityEngine::TextAnchor;
            inst fn get_unityTextGenerator() -> crate::UnityEngine::TextGeneratorType;
            inst fn get_unityTextOutlineColor() -> crate::UnityEngine::Color;
            inst fn get_unityTextOutlineWidth() -> f32;
            inst fn get_unityTextOverflowPosition() -> crate::UnityEngine::UIElements::TextOverflowPosition;
            inst fn get_ve() -> __il::Gc<crate::UnityEngine::UIElements::VisualElement>;
            inst fn get_visibility() -> crate::UnityEngine::UIElements::Visibility;
            inst fn get_whiteSpace() -> crate::UnityEngine::UIElements::WhiteSpace;
            inst fn get_width() -> f32;
            inst fn get_wordSpacing() -> f32;
        }
    }
}
