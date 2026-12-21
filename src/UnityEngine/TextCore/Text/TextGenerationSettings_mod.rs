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
            pub fontAsset: __il::Gc<crate::UnityEngine::TextCore::Text::FontAsset>,
            pub fontStyle: crate::UnityEngine::TextCore::Text::FontStyles,
            pub textSettings: __il::Gc<crate::UnityEngine::TextCore::Text::TextSettings>,
            pub textAlignment: crate::UnityEngine::TextCore::Text::TextAlignment,
            pub overflowMode: crate::UnityEngine::TextCore::Text::TextOverflowMode,
            pub color: crate::UnityEngine::Color,
            pub shouldConvertToLinearSpace: bool,
            pub fontSize: i32,
            pub emojiFallbackSupport: bool,
            pub richText: bool,
            pub isRightToLeft: bool,
            pub extraPadding: f32,
            pub parseControlCharacters: bool,
            pub isPlaceholder: bool,
            pub characterSpacing: f32,
            pub wordSpacing: f32,
            pub paragraphSpacing: f32,
            pub textWrappingMode: crate::UnityEngine::TextCore::Text::TextWrappingMode,
            pub fontWeight: crate::UnityEngine::TextCore::Text::TextFontWeight,
            pub isIMGUI: bool,
            pub pixelsPerPoint: f32,
        }
        consts {
            autoSize: bool = false;
            charWidthMaxAdj: f32 = 0f32;
            firstVisibleCharacter: i32 = 0i32;
            fontSizeMax: f32 = 0f32;
            fontSizeMin: f32 = 0f32;
            lineSpacing: f32 = 0f32;
            lineSpacingMax: f32 = 0f32;
            maxVisibleCharacters: i32 = 99999i32;
            maxVisibleLines: i32 = 99999i32;
            maxVisibleWords: i32 = 99999i32;
            tagNoParsing: bool = false;
            useMaxVisibleDescender: bool = false;
            wordWrappingRatio: f32 = 0.4f32;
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
