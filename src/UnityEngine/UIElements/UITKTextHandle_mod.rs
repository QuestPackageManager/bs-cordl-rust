use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UITKTextHandle")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "UITKTextHandle", feature = "UnityEngine+UIElements+UITKTextHandle")]
    class UITKTextHandle: crate::UnityEngine::TextCore::Text::TextHandle {
        fields {
            pub m_ATGTextEventHandler: __il::Gc<crate::UnityEngine::UIElements::ATGTextEventHandler>,
            pub m_Links: __il::Gc<crate::System::Collections::Generic::List_1<crate::System::ValueTuple_3<i32, crate::UnityEngine::TextCore::RichTextTagParser_TagType, __il::Gc<__il::Il2CppString>>>>,
            pub atgHyperlinkColor: crate::UnityEngine::Color,
            pub uvsAreGenerated: bool,
            pub _LastPixelPerPoint_k__BackingField: f32,
            pub _MeasuredWidth_k__BackingField: crate::System::Nullable_1<f32>,
            pub _RoundedWidth_k__BackingField: f32,
            pub _ATGMeasuredWidth_k__BackingField: crate::System::Nullable_1<f32>,
            pub _ATGRoundedWidth_k__BackingField: f32,
            pub m_TextEventHandler: __il::Gc<crate::UnityEngine::UIElements::TextEventHandler>,
            pub m_TextElement: __il::Gc<crate::UnityEngine::UIElements::TextElement>,
        }
        methods {
            inst fn ATGFindIntersectingLink(point: crate::UnityEngine::Vector2) -> crate::System::ValueTuple_2<crate::UnityEngine::TextCore::RichTextTagParser_TagType, __il::Gc<__il::Il2CppString>>;
            virtual(5) fn AddToPermanentCacheAndGenerateMesh();
            inst fn CacheTextGenerationInfo();
            inst fn ComputeNativeTextSize(textToMeasure: __il::ByRef<__il::Gc<__il::Il2CppString>>, width: f32, widthMode: crate::UnityEngine::UIElements::VisualElement_MeasureMode, height: f32, heightMode: crate::UnityEngine::UIElements::VisualElement_MeasureMode, fontsize: crate::System::Nullable_1<f32>);
            inst fn ComputeSettingsAndUpdate();
            inst fn ComputeTextSize_ByRef_f32_Nullable_1_1(textToMeasure: __il::ByRef<crate::UnityEngine::TextCore::Text::RenderedText>, width: f32, height: f32, fontsize: crate::System::Nullable_1<f32>) -> crate::UnityEngine::Vector2 = "ComputeTextSize";
            inst fn ComputeTextSize_Il2CppString_VisualElement_MeasureMode_f32_VisualElement_MeasureMode_Nullable_1_0(textToMeasure: __il::Gc<__il::Il2CppString>, width: f32, widthMode: crate::UnityEngine::UIElements::VisualElement_MeasureMode, height: f32, heightMode: crate::UnityEngine::UIElements::VisualElement_MeasureMode, fontsize: crate::System::Nullable_1<f32>) -> crate::UnityEngine::Vector2 = "ComputeTextSize";
            inst fn ConvertUssToNativeTextGenerationSettings(textToMeasure: __il::Gc<__il::Il2CppString>, fontsize: crate::System::Nullable_1<f32>) -> bool;
            virtual(11) fn ConvertUssToTextGenerationSettings(populateScreenRect: bool, fontsize: crate::System::Nullable_1<f32>) -> bool;
            inst fn EnsureIsReadyForJobs();
            inst fn GetICUAsset() -> __il::Gc<crate::UnityEngine::TextAsset>;
            static fn GetICUAssetStaticFalback() -> __il::Gc<crate::UnityEngine::TextAsset>;
            virtual(4) fn GetPixelsPerPoint() -> f32;
            inst fn GetTextOverflowMode() -> crate::UnityEngine::TextCore::Text::TextOverflowMode;
            inst fn GetVertexPadding(fontAsset: __il::Gc<crate::UnityEngine::TextCore::Text::FontAsset>) -> f32;
            inst fn HandleATag();
            inst fn HandleLinkAndATagCallbacks();
            inst fn HandleLinkTag();
            inst fn HasMissingGlyphs(textInfo: __il::ValueTypePadding<24>, missingGlyphsPerFontAsset: __il::ByRefMut<__il::Gc<crate::System::Collections::Generic::Dictionary_2<i32, __il::Gc<crate::System::Collections::Generic::HashSet_1<u32>>>>>) -> bool;
            inst fn InitTextLib();
            virtual(10) fn IsAdvancedTextEnabledForElement() -> bool;
            inst fn IsElided() -> bool;
            ctor fn New(te: __il::Gc<crate::UnityEngine::UIElements::TextElement>);
            inst fn ProcessMeshInfos(textInfo: __il::ValueTypePadding<24>, textElementIndicesByMesh: __il::ByRefMut<__il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Collections::Generic::List_1<i32>>>>>>>, hasMultipleColorsByMesh: __il::ByRefMut<__il::Gc<crate::System::Collections::Generic::List_1<bool>>>);
            inst fn ReleaseResourcesIfPossible();
            virtual(6) fn RemoveFromPermanentCacheATG();
            virtual(7) fn SetDirty();
            inst fn ShapeText();
            inst fn TextLibraryCanElide() -> bool;
            inst fn UpdateATGTextEventHandler();
            inst fn UpdateMesh();
            inst fn UpdateNative(generateNativeSettings: bool) -> crate::System::ValueTuple_2<__il::ValueTypePadding<24>, bool>;
            inst fn _ctor(te: __il::Gc<crate::UnityEngine::UIElements::TextElement>) = ".ctor";
            inst fn get_ATGMeasuredWidth() -> crate::System::Nullable_1<f32>;
            inst fn get_ATGRoundedWidth() -> f32;
            virtual(8) fn get_IsPlaceholder() -> bool;
            inst fn get_LastPixelPerPoint() -> f32;
            inst fn get_Links() -> __il::Gc<crate::System::Collections::Generic::List_1<crate::System::ValueTuple_3<i32, crate::UnityEngine::TextCore::RichTextTagParser_TagType, __il::Gc<__il::Il2CppString>>>>;
            inst fn get_MeasuredWidth() -> crate::System::Nullable_1<f32>;
            inst fn get_RoundedWidth() -> f32;
            inst fn get_textLib() -> __il::Gc<__il::Il2CppObject>;
            inst fn hasLinkAndHyperlink() -> crate::System::ValueTuple_2<bool, bool>;
            inst fn set_ATGMeasuredWidth(value: crate::System::Nullable_1<f32>);
            inst fn set_ATGRoundedWidth(value: f32);
            inst fn set_LastPixelPerPoint(value: f32);
            inst fn set_MeasuredWidth(value: crate::System::Nullable_1<f32>);
            inst fn set_RoundedWidth(value: f32);
        }
    }
}
