use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UITKTextHandle")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "UITKTextHandle", feature = "UnityEngine+UIElements+UITKTextHandle")]
    class UITKTextHandle: crate::UnityEngine::TextCore::Text::TextHandle {
        fields {
            pub m_ATGTextEventHandler: __il::Gc<crate::UnityEngine::UIElements::ATGTextEventHandler>,
            pub m_Links: __il::Gc<crate::System::Collections::Generic::List_1<crate::System::ValueTuple_3<i32, crate::UnityEngine::TextCore::RichTextTagParser_TagType, __il::Gc<__il::Il2CppString>>>>,
            pub _MeasuredSizes_k__BackingField: crate::UnityEngine::Vector2,
            pub _RoundedSizes_k__BackingField: crate::UnityEngine::Vector2,
            pub _ATGMeasuredSizes_k__BackingField: crate::UnityEngine::Vector2,
            pub _ATGRoundedSizes_k__BackingField: crate::UnityEngine::Vector2,
            pub m_TextEventHandler: __il::Gc<crate::UnityEngine::UIElements::TextEventHandler>,
            pub m_TextElement: __il::Gc<crate::UnityEngine::UIElements::TextElement>,
            pub wasAdvancedTextEnabledForElement: bool,
        }
        methods {
            inst fn ATGFindIntersectingLink(point: crate::UnityEngine::Vector2) -> crate::System::ValueTuple_2<crate::UnityEngine::TextCore::RichTextTagParser_TagType, __il::Gc<__il::Il2CppString>>;
            virtual(4) fn AddTextInfoToPermanentCache();
            inst fn ComputeNativeTextSize(textToMeasure: __il::ByRef<crate::UnityEngine::TextCore::Text::RenderedText>, width: f32, height: f32);
            inst fn ComputeSettingsAndUpdate();
            inst fn ComputeTextSize(textToMeasure: __il::ByRef<crate::UnityEngine::TextCore::Text::RenderedText>, width: f32, height: f32) -> crate::UnityEngine::Vector2;
            inst fn ConvertUssToNativeTextGenerationSettings() -> bool;
            virtual(8) fn ConvertUssToTextGenerationSettings() -> bool;
            inst fn GetICUAsset() -> __il::Gc<crate::UnityEngine::TextAsset>;
            static fn GetICUAssetStaticFalback() -> __il::Gc<crate::UnityEngine::TextAsset>;
            inst fn GetTextOverflowMode() -> crate::UnityEngine::TextCore::Text::TextOverflowMode;
            inst fn GetVertexPadding(fontAsset: __il::Gc<crate::UnityEngine::TextCore::Text::FontAsset>) -> f32;
            inst fn HandleATag();
            inst fn HandleLinkAndATagCallbacks();
            inst fn HandleLinkTag();
            virtual(7) fn IsAdvancedTextEnabledForElement() -> bool;
            ctor fn New(te: __il::Gc<crate::UnityEngine::UIElements::TextElement>);
            inst fn TextLibraryCanElide() -> bool;
            inst fn UpdateATGTextEventHandler(setting: crate::UnityEngine::TextCore::NativeTextGenerationSettings);
            inst fn UpdateMesh();
            inst fn UpdateNative(success: __il::ByRefMut<bool>) -> __il::ValueTypePadding<8>;
            inst fn _ctor(te: __il::Gc<crate::UnityEngine::UIElements::TextElement>) = ".ctor";
            inst fn get_ATGMeasuredSizes() -> crate::UnityEngine::Vector2;
            inst fn get_ATGRoundedSizes() -> crate::UnityEngine::Vector2;
            virtual(5) fn get_IsPlaceholder() -> bool;
            inst fn get_Links() -> __il::Gc<crate::System::Collections::Generic::List_1<crate::System::ValueTuple_3<i32, crate::UnityEngine::TextCore::RichTextTagParser_TagType, __il::Gc<__il::Il2CppString>>>>;
            inst fn get_MeasuredSizes() -> crate::UnityEngine::Vector2;
            inst fn get_RoundedSizes() -> crate::UnityEngine::Vector2;
            inst fn get_TextLib() -> __il::Gc<__il::Il2CppObject>;
            inst fn hasLinkAndHyperlink() -> crate::System::ValueTuple_2<bool, bool>;
            inst fn set_ATGMeasuredSizes(value: crate::UnityEngine::Vector2);
            inst fn set_ATGRoundedSizes(value: crate::UnityEngine::Vector2);
            inst fn set_MeasuredSizes(value: crate::UnityEngine::Vector2);
            inst fn set_RoundedSizes(value: crate::UnityEngine::Vector2);
        }
    }
}
