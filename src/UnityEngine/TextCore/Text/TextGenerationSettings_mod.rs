use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+TextCore+Text+TextGenerationSettings")]
cordl_type! {
    #[il2cpp("UnityEngine.TextCore.Text", "TextGenerationSettings", feature = "UnityEngine+TextCore+Text+TextGenerationSettings")]
    class TextGenerationSettings: __il::Il2CppObject {
        implements {
            crate::System::IEquatable_1<__il::Gc<crate::UnityEngine::TextCore::Text::TextGenerationSettings>>,
        }
        fields {
            pub m_RenderedText: crate::UnityEngine::TextCore::Text::RenderedText,
            pub m_CachedRenderedText: __il::Gc<__il::Il2CppString>,
            pub screenRect: crate::UnityEngine::Rect,
            pub margins: crate::UnityEngine::Vector4,
            pub pixelsPerPoint: f32,
            pub isEditorRenderingModeBitmap: bool,
            pub fontAsset: __il::Gc<crate::UnityEngine::TextCore::Text::FontAsset>,
            pub material: __il::Gc<crate::UnityEngine::Material>,
            pub spriteAsset: __il::Gc<crate::UnityEngine::TextCore::Text::SpriteAsset>,
            pub styleSheet: __il::Gc<crate::UnityEngine::TextCore::Text::TextStyleSheet>,
            pub fontStyle: crate::UnityEngine::TextCore::Text::FontStyles,
            pub textSettings: __il::Gc<crate::UnityEngine::TextCore::Text::TextSettings>,
            pub textAlignment: crate::UnityEngine::TextCore::Text::TextAlignment,
            pub overflowMode: crate::UnityEngine::TextCore::Text::TextOverflowMode,
            pub wordWrappingRatio: f32,
            pub color: crate::UnityEngine::Color,
            pub fontColorGradient: __il::Gc<crate::UnityEngine::TextCore::Text::TextColorGradient>,
            pub fontColorGradientPreset: __il::Gc<crate::UnityEngine::TextCore::Text::TextColorGradient>,
            pub tintSprites: bool,
            pub overrideRichTextColors: bool,
            pub shouldConvertToLinearSpace: bool,
            pub fontSize: f32,
            pub autoSize: bool,
            pub fontSizeMin: f32,
            pub fontSizeMax: f32,
            pub fontFeatures: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::TextCore::Text::OTL_FeatureTag>>,
            pub emojiFallbackSupport: bool,
            pub richText: bool,
            pub isRightToLeft: bool,
            pub extraPadding: f32,
            pub parseControlCharacters: bool,
            pub isOrthographic: bool,
            pub isPlaceholder: bool,
            pub tagNoParsing: bool,
            pub characterSpacing: f32,
            pub wordSpacing: f32,
            pub lineSpacing: f32,
            pub paragraphSpacing: f32,
            pub lineSpacingMax: f32,
            pub textWrappingMode: crate::UnityEngine::TextCore::Text::TextWrappingMode,
            pub maxVisibleCharacters: i32,
            pub maxVisibleWords: i32,
            pub maxVisibleLines: i32,
            pub firstVisibleCharacter: i32,
            pub useMaxVisibleDescender: bool,
            pub fontWeight: crate::UnityEngine::TextCore::Text::TextFontWeight,
            pub pageToDisplay: i32,
            pub horizontalMapping: crate::UnityEngine::TextCore::Text::TextureMapping,
            pub verticalMapping: crate::UnityEngine::TextCore::Text::TextureMapping,
            pub uvLineOffset: f32,
            pub geometrySortingOrder: crate::UnityEngine::TextCore::Text::VertexSortingOrder,
            pub inverseYAxis: bool,
            pub isIMGUI: bool,
            pub charWidthMaxAdj: f32,
            pub inputSource: crate::UnityEngine::TextCore::Text::TextInputSource,
        }
        methods {
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_TextGenerationSettings0(other: __il::Gc<crate::UnityEngine::TextCore::Text::TextGenerationSettings>) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New();
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor() = ".ctor";
            inst fn get_renderedText() -> crate::UnityEngine::TextCore::Text::RenderedText;
            inst fn get_text() -> __il::Gc<__il::Il2CppString>;
            static fn op_Inequality(left: __il::Gc<crate::UnityEngine::TextCore::Text::TextGenerationSettings>, right: __il::Gc<crate::UnityEngine::TextCore::Text::TextGenerationSettings>) -> bool;
            inst fn set_renderedText(value: crate::UnityEngine::TextCore::Text::RenderedText);
            inst fn set_text(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
