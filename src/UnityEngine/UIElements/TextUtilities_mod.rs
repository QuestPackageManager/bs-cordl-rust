use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+TextUtilities")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "TextUtilities", feature = "UnityEngine+UIElements+TextUtilities")]
    class TextUtilities: __il::Il2CppObject {
        methods {
            static fn GetFontAsset(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>) -> __il::Gc<crate::UnityEngine::TextCore::Text::FontAsset>;
            static fn GetTextCoreSettingsForElement(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, ignoreColors: bool) -> crate::UnityEngine::UIElements::UIR::TextCoreSettings;
            static fn GetTextSettingsFrom(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>) -> __il::Gc<crate::UnityEngine::TextCore::Text::TextSettings>;
            static fn IsAdvancedTextEnabledForElement(te: __il::Gc<crate::UnityEngine::UIElements::TextElement>) -> bool;
            static fn IsFontAssigned(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>) -> bool;
            static fn MeasureVisualElementTextSize(te: __il::Gc<crate::UnityEngine::UIElements::TextElement>, textToMeasure: __il::ByRef<crate::UnityEngine::TextCore::Text::RenderedText>, width: f32, widthMode: crate::UnityEngine::UIElements::VisualElement_MeasureMode, height: f32, heightMode: crate::UnityEngine::UIElements::VisualElement_MeasureMode) -> crate::UnityEngine::Vector2;
            static fn toTextCore_TextOverflow_OverflowInternal1(textOverflow: crate::UnityEngine::UIElements::TextOverflow, overflow: crate::UnityEngine::UIElements::OverflowInternal) -> crate::UnityEngine::TextCore::TextOverflow = "toTextCore";
            static fn toTextCore_WhiteSpace__cordl_bool0(whiteSpace: crate::UnityEngine::UIElements::WhiteSpace, isInputField: bool) -> crate::UnityEngine::TextCore::WhiteSpace = "toTextCore";
            static fn toTextWrappingMode(whiteSpace: crate::UnityEngine::UIElements::WhiteSpace) -> crate::UnityEngine::TextCore::Text::TextWrappingMode;
        }
    }
}
