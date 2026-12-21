use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+TextUtilities")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "TextUtilities", feature = "UnityEngine+UIElements+TextUtilities")]
    class TextUtilities: __il::Il2CppObject {
        methods {
            static fn GetFontAsset(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>) -> __il::Gc<crate::UnityEngine::TextCore::Text::FontAsset>;
            static fn GetTextCoreSettingsForElement(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, ignoreColors: bool) -> crate::UnityEngine::UIElements::UIR::TextCoreSettings;
            static fn GetTextSettingsFrom(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>) -> __il::Gc<crate::UnityEngine::TextCore::Text::TextSettings>;
            static fn IsAdvancedTextEnabledForElement(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>) -> bool;
            static fn IsAdvancedTextEnabledForPanel(panel: __il::Gc<crate::UnityEngine::UIElements::IPanel>) -> bool;
            static fn IsFontAssigned(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>) -> bool;
            static fn MeasureVisualElementTextSize_ByRef1(te: __il::Gc<crate::UnityEngine::UIElements::TextElement>, textToMeasure: __il::ByRef<crate::UnityEngine::TextCore::Text::RenderedText>, width: f32, widthMode: crate::UnityEngine::UIElements::VisualElement_MeasureMode, height: f32, heightMode: crate::UnityEngine::UIElements::VisualElement_MeasureMode, fontsize: crate::System::Nullable_1<f32>) -> crate::UnityEngine::Vector2 = "MeasureVisualElementTextSize";
            static fn MeasureVisualElementTextSize_Il2CppString0(te: __il::Gc<crate::UnityEngine::UIElements::TextElement>, textToMeasure: __il::Gc<__il::Il2CppString>, width: f32, widthMode: crate::UnityEngine::UIElements::VisualElement_MeasureMode, height: f32, heightMode: crate::UnityEngine::UIElements::VisualElement_MeasureMode, fontsize: crate::System::Nullable_1<f32>) -> crate::UnityEngine::Vector2 = "MeasureVisualElementTextSize";
            static fn PostProcessMeasuredSize(te: __il::Gc<crate::UnityEngine::UIElements::TextElement>, measuredSize: crate::UnityEngine::Vector2, width: f32, widthMode: crate::UnityEngine::UIElements::VisualElement_MeasureMode, height: f32, heightMode: crate::UnityEngine::UIElements::VisualElement_MeasureMode, pixelsPerPoint: f32) -> crate::UnityEngine::Vector2;
            static fn toTextCore(textOverflow: crate::UnityEngine::UIElements::TextOverflow, overflow: crate::UnityEngine::UIElements::OverflowInternal, position: crate::UnityEngine::UIElements::TextOverflowPosition) -> crate::UnityEngine::TextCore::TextOverflow;
            static fn toTextWrappingMode(whiteSpace: crate::UnityEngine::UIElements::WhiteSpace, isSingleLineInputField: bool) -> crate::UnityEngine::TextCore::Text::TextWrappingMode;
        }
    }
}
