use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+TextCore+Text+TextElementInfo")]
cordl_type! {
    #[il2cpp("UnityEngine.TextCore.Text", "TextElementInfo", feature = "UnityEngine+TextCore+Text+TextElementInfo")]
    struct TextElementInfo {
        fields {
            pub character: u32,
            pub index: i32,
            pub elementType: crate::UnityEngine::TextCore::Text::TextElementType,
            pub stringLength: i32,
            pub textElement: __il::Gc<crate::UnityEngine::TextCore::Text::TextElement>,
            pub alternativeGlyph: __il::Gc<crate::UnityEngine::TextCore::Glyph>,
            pub fontAsset: __il::Gc<crate::UnityEngine::TextCore::Text::FontAsset>,
            pub spriteAsset: __il::Gc<crate::UnityEngine::TextCore::Text::SpriteAsset>,
            pub spriteIndex: i32,
            pub material: __il::Gc<crate::UnityEngine::Material>,
            pub materialReferenceIndex: i32,
            pub isUsingAlternateTypeface: bool,
            pub pointSize: f32,
            pub lineNumber: i32,
            pub pageNumber: i32,
            pub vertexIndex: i32,
            pub vertexTopLeft: crate::UnityEngine::TextCore::Text::TextVertex,
            pub vertexBottomLeft: crate::UnityEngine::TextCore::Text::TextVertex,
            pub vertexTopRight: crate::UnityEngine::TextCore::Text::TextVertex,
            pub vertexBottomRight: crate::UnityEngine::TextCore::Text::TextVertex,
            pub topLeft: crate::UnityEngine::Vector3,
            pub bottomLeft: crate::UnityEngine::Vector3,
            pub topRight: crate::UnityEngine::Vector3,
            pub bottomRight: crate::UnityEngine::Vector3,
            pub origin: f32,
            pub ascender: f32,
            pub baseLine: f32,
            pub descender: f32,
            pub adjustedAscender: f32,
            pub adjustedDescender: f32,
            pub adjustedHorizontalAdvance: f32,
            pub xAdvance: f32,
            pub aspectRatio: f32,
            pub scale: f32,
            pub color: crate::UnityEngine::Color32,
            pub underlineColor: crate::UnityEngine::Color32,
            pub underlineVertexIndex: i32,
            pub strikethroughColor: crate::UnityEngine::Color32,
            pub strikethroughVertexIndex: i32,
            pub highlightColor: crate::UnityEngine::Color32,
            pub highlightState: crate::UnityEngine::TextCore::Text::HighlightState,
            pub style: crate::UnityEngine::TextCore::Text::FontStyles,
            pub isVisible: bool,
        }
        methods {
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
