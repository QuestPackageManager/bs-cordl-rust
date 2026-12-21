use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+TextCore+TextSpan")]
cordl_type! {
    #[il2cpp("UnityEngine.TextCore", "TextSpan", feature = "UnityEngine+TextCore+TextSpan")]
    struct TextSpan {
        fields {
            pub startIndex: i32,
            pub length: i32,
            pub fontAsset: crate::System::IntPtr,
            pub gradientAsset: crate::System::IntPtr,
            pub fontSize: i32,
            pub color: crate::UnityEngine::Color32,
            pub fontStyle: crate::UnityEngine::TextCore::Text::FontStyles,
            pub fontWeight: crate::UnityEngine::TextCore::Text::TextFontWeight,
            pub mspace: i32,
            pub mspaceUnitType: crate::UnityEngine::TextCore::RichTextTagParser_TagUnitType,
            pub cspace: i32,
            pub cspaceUnitType: crate::UnityEngine::TextCore::RichTextTagParser_TagUnitType,
            pub linkID: i32,
            pub alignment: crate::UnityEngine::TextCore::HorizontalAlignment,
            pub highlightColor: crate::UnityEngine::Color32,
            pub highlightPadding: crate::UnityEngine::Vector4,
            pub spriteMetrics: crate::UnityEngine::TextCore::GlyphMetrics,
            pub spriteID: crate::UnityEngine::EntityId,
            pub spriteTint: bool,
            pub spriteScale: i32,
            pub spriteColor: crate::UnityEngine::Color32,
            pub margin: i32,
            pub marginDirection: crate::UnityEngine::TextCore::MarginDirection,
            pub marginUnitType: crate::UnityEngine::TextCore::RichTextTagParser_TagUnitType,
            pub lineHeight: i32,
            pub lineHeightUnitType: crate::UnityEngine::TextCore::RichTextTagParser_TagUnitType,
            pub indent: i32,
            pub indentUnitType: crate::UnityEngine::TextCore::RichTextTagParser_TagUnitType,
            pub vOffset: i32,
            pub vOffsetUnitType: crate::UnityEngine::TextCore::RichTextTagParser_TagUnitType,
            pub subscriptNestingLevel: i8,
            pub superscriptNestingLevel: i8,
        }
        methods {
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
