use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+TextGenerationSettings")]
cordl_type! {
    #[il2cpp("UnityEngine", "TextGenerationSettings", feature = "UnityEngine+TextGenerationSettings")]
    struct TextGenerationSettings {
        fields {
            pub font: __il::Gc<crate::UnityEngine::Font>,
            pub color: crate::UnityEngine::Color,
            pub fontSize: i32,
            pub lineSpacing: f32,
            pub richText: bool,
            pub scaleFactor: f32,
            pub fontStyle: crate::UnityEngine::FontStyle,
            pub textAnchor: crate::UnityEngine::TextAnchor,
            pub alignByGeometry: bool,
            pub resizeTextForBestFit: bool,
            pub resizeTextMinSize: i32,
            pub resizeTextMaxSize: i32,
            pub updateBounds: bool,
            pub verticalOverflow: crate::UnityEngine::VerticalWrapMode,
            pub horizontalOverflow: crate::UnityEngine::HorizontalWrapMode,
            pub generationExtents: crate::UnityEngine::Vector2,
            pub pivot: crate::UnityEngine::Vector2,
            pub generateOutOfBounds: bool,
        }
        methods {
            inst fn CompareColors(left: crate::UnityEngine::Color, right: crate::UnityEngine::Color) -> bool;
            inst fn CompareVector2(left: crate::UnityEngine::Vector2, right: crate::UnityEngine::Vector2) -> bool;
            inst fn Equals(other: crate::UnityEngine::TextGenerationSettings) -> bool;
        }
    }
}
