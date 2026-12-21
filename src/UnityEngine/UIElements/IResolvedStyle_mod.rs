use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+IResolvedStyle")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "IResolvedStyle", feature = "UnityEngine+UIElements+IResolvedStyle")]
    interface IResolvedStyle {
        methods {
            virtual(0) fn get_alignContent() -> crate::UnityEngine::UIElements::Align;
            virtual(1) fn get_alignItems() -> crate::UnityEngine::UIElements::Align;
            virtual(2) fn get_alignSelf() -> crate::UnityEngine::UIElements::Align;
            virtual(3) fn get_backgroundColor() -> crate::UnityEngine::Color;
            virtual(4) fn get_backgroundImage() -> crate::UnityEngine::UIElements::Background;
            virtual(5) fn get_backgroundPositionX() -> crate::UnityEngine::UIElements::BackgroundPosition;
            virtual(6) fn get_backgroundPositionY() -> crate::UnityEngine::UIElements::BackgroundPosition;
            virtual(7) fn get_backgroundRepeat() -> crate::UnityEngine::UIElements::BackgroundRepeat;
            virtual(8) fn get_backgroundSize() -> crate::UnityEngine::UIElements::BackgroundSize;
            virtual(9) fn get_borderBottomColor() -> crate::UnityEngine::Color;
            virtual(10) fn get_borderBottomLeftRadius() -> f32;
            virtual(11) fn get_borderBottomRightRadius() -> f32;
            virtual(12) fn get_borderBottomWidth() -> f32;
            virtual(13) fn get_borderLeftColor() -> crate::UnityEngine::Color;
            virtual(14) fn get_borderLeftWidth() -> f32;
            virtual(15) fn get_borderRightColor() -> crate::UnityEngine::Color;
            virtual(16) fn get_borderRightWidth() -> f32;
            virtual(17) fn get_borderTopColor() -> crate::UnityEngine::Color;
            virtual(18) fn get_borderTopLeftRadius() -> f32;
            virtual(19) fn get_borderTopRightRadius() -> f32;
            virtual(20) fn get_borderTopWidth() -> f32;
            virtual(21) fn get_bottom() -> f32;
            virtual(22) fn get_color() -> crate::UnityEngine::Color;
            virtual(23) fn get_display() -> crate::UnityEngine::UIElements::DisplayStyle;
            virtual(24) fn get_flexBasis() -> crate::UnityEngine::UIElements::StyleFloat;
            virtual(25) fn get_flexDirection() -> crate::UnityEngine::UIElements::FlexDirection;
            virtual(26) fn get_flexGrow() -> f32;
            virtual(27) fn get_flexShrink() -> f32;
            virtual(28) fn get_flexWrap() -> crate::UnityEngine::UIElements::Wrap;
            virtual(29) fn get_fontSize() -> f32;
            virtual(30) fn get_height() -> f32;
            virtual(31) fn get_justifyContent() -> crate::UnityEngine::UIElements::Justify;
            virtual(32) fn get_left() -> f32;
            virtual(33) fn get_letterSpacing() -> f32;
            virtual(34) fn get_marginBottom() -> f32;
            virtual(35) fn get_marginLeft() -> f32;
            virtual(36) fn get_marginRight() -> f32;
            virtual(37) fn get_marginTop() -> f32;
            virtual(38) fn get_maxHeight() -> crate::UnityEngine::UIElements::StyleFloat;
            virtual(39) fn get_maxWidth() -> crate::UnityEngine::UIElements::StyleFloat;
            virtual(40) fn get_minHeight() -> crate::UnityEngine::UIElements::StyleFloat;
            virtual(41) fn get_minWidth() -> crate::UnityEngine::UIElements::StyleFloat;
            virtual(42) fn get_opacity() -> f32;
            virtual(43) fn get_paddingBottom() -> f32;
            virtual(44) fn get_paddingLeft() -> f32;
            virtual(45) fn get_paddingRight() -> f32;
            virtual(46) fn get_paddingTop() -> f32;
            virtual(47) fn get_position() -> crate::UnityEngine::UIElements::Position;
            virtual(48) fn get_right() -> f32;
            virtual(49) fn get_rotate() -> crate::UnityEngine::UIElements::Rotate;
            virtual(50) fn get_scale() -> crate::UnityEngine::UIElements::Scale;
            virtual(51) fn get_textOverflow() -> crate::UnityEngine::UIElements::TextOverflow;
            virtual(52) fn get_top() -> f32;
            virtual(53) fn get_transformOrigin() -> crate::UnityEngine::Vector3;
            virtual(54) fn get_transitionDelay() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::UnityEngine::UIElements::TimeValue>>;
            virtual(55) fn get_transitionDuration() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::UnityEngine::UIElements::TimeValue>>;
            virtual(56) fn get_transitionProperty() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::UnityEngine::UIElements::StylePropertyName>>;
            virtual(57) fn get_transitionTimingFunction() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::UnityEngine::UIElements::EasingFunction>>;
            virtual(58) fn get_translate() -> crate::UnityEngine::Vector3;
            virtual(59) fn get_unityBackgroundImageTintColor() -> crate::UnityEngine::Color;
            virtual(60) fn get_unityEditorTextRenderingMode() -> crate::UnityEngine::UIElements::EditorTextRenderingMode;
            virtual(61) fn get_unityFont() -> __il::Gc<crate::UnityEngine::Font>;
            virtual(62) fn get_unityFontDefinition() -> crate::UnityEngine::UIElements::FontDefinition;
            virtual(63) fn get_unityFontStyleAndWeight() -> crate::UnityEngine::FontStyle;
            virtual(64) fn get_unityParagraphSpacing() -> f32;
            virtual(65) fn get_unitySliceBottom() -> i32;
            virtual(66) fn get_unitySliceLeft() -> i32;
            virtual(67) fn get_unitySliceRight() -> i32;
            virtual(68) fn get_unitySliceScale() -> f32;
            virtual(69) fn get_unitySliceTop() -> i32;
            virtual(70) fn get_unityTextAlign() -> crate::UnityEngine::TextAnchor;
            virtual(71) fn get_unityTextGenerator() -> crate::UnityEngine::TextGeneratorType;
            virtual(72) fn get_unityTextOutlineColor() -> crate::UnityEngine::Color;
            virtual(73) fn get_unityTextOutlineWidth() -> f32;
            virtual(74) fn get_unityTextOverflowPosition() -> crate::UnityEngine::UIElements::TextOverflowPosition;
            virtual(75) fn get_visibility() -> crate::UnityEngine::UIElements::Visibility;
            virtual(76) fn get_whiteSpace() -> crate::UnityEngine::UIElements::WhiteSpace;
            virtual(77) fn get_width() -> f32;
            virtual(78) fn get_wordSpacing() -> f32;
        }
    }
}
