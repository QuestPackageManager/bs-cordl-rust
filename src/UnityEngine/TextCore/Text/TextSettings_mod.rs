use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+TextCore+Text+TextSettings")]
cordl_type! {
    #[il2cpp("UnityEngine.TextCore.Text", "TextSettings", feature = "UnityEngine+TextCore+Text+TextSettings")]
    class TextSettings: crate::UnityEngine::ScriptableObject, marker = UnityObject {
        fields {
            pub m_Version: __il::Gc<__il::Il2CppString>,
            pub m_DefaultFontAsset: __il::Gc<crate::UnityEngine::TextCore::Text::FontAsset>,
            pub m_DefaultFontAssetPath: __il::Gc<__il::Il2CppString>,
            pub m_FallbackFontAssets: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::TextCore::Text::FontAsset>>>,
            pub m_FallbackOSFontAssets: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::TextCore::Text::FontAsset>>>,
            pub m_MatchMaterialPreset: bool,
            pub m_MissingCharacterUnicode: i32,
            pub m_ClearDynamicDataOnBuild: bool,
            pub m_EnableEmojiSupport: bool,
            pub m_EmojiFallbackTextAssets: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::TextCore::Text::TextAsset>>>,
            pub m_DefaultSpriteAsset: __il::Gc<crate::UnityEngine::TextCore::Text::SpriteAsset>,
            pub m_DefaultSpriteAssetPath: __il::Gc<__il::Il2CppString>,
            pub m_FallbackSpriteAssets: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::TextCore::Text::SpriteAsset>>>,
            pub m_MissingSpriteCharacterUnicode: u32,
            pub m_DefaultStyleSheet: __il::Gc<crate::UnityEngine::TextCore::Text::TextStyleSheet>,
            pub m_StyleSheetsResourcePath: __il::Gc<__il::Il2CppString>,
            pub m_DefaultColorGradientPresetsPath: __il::Gc<__il::Il2CppString>,
            pub m_UnicodeLineBreakingRules: __il::Gc<crate::UnityEngine::TextCore::Text::UnicodeLineBreakingRules>,
            pub m_DisplayWarnings: bool,
            pub m_FontLookup: __il::Gc<crate::System::Collections::Generic::Dictionary_2<i32, __il::Gc<crate::UnityEngine::TextCore::Text::FontAsset>>>,
            pub m_FontReferences: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::TextCore::Text::TextSettings_FontReferenceMap>>,
            pub m_NativeTextSettings: crate::System::IntPtr,
            pub m_IsNativeTextSettingsDirty: bool,
        }
        types {
            #[cfg(feature = "UnityEngine+TextCore+Text+TextSettings+FontReferenceMap")]
            pub FontReferenceMap = crate::UnityEngine::TextCore::Text::TextSettings_FontReferenceMap;
        }
        methods {
            static fn CreateNativeObject(fallbacks: __il::Gc<__il::Il2CppArray<crate::System::IntPtr>>, managedObject: crate::System::IntPtr) -> crate::System::IntPtr;
            static fn CreateNativeObject_Injected(fallbacks: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, managedObject: crate::System::IntPtr) -> crate::System::IntPtr;
            static fn DestroyNativeObject(m_NativeTextSettings: crate::System::IntPtr, managedObject: crate::System::IntPtr);
            inst fn GetCachedFontAsset(font: __il::Gc<crate::UnityEngine::Font>) -> __il::Gc<crate::UnityEngine::TextCore::Text::FontAsset>;
            inst fn GetDefaultFont() -> __il::Gc<crate::UnityEngine::TextCore::Text::FontAsset>;
            virtual(4) fn GetFallbackFontAssets(isRaster: bool, textPixelSize: i32) -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::TextCore::Text::FontAsset>>>;
            inst fn GetGlobalFallbacks() -> __il::Gc<__il::Il2CppArray<crate::System::IntPtr>>;
            inst fn GetOSFontAssetList() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::TextCore::Text::FontAsset>>>;
            inst fn InitializeFontReferenceLookup();
            ctor fn New();
            inst fn OnDestroy();
            inst fn OnEnable();
            inst fn SetNativeTextSettingsDirty();
            static fn UpdateFallbacks(ptr: crate::System::IntPtr, fallbacks: __il::Gc<__il::Il2CppArray<crate::System::IntPtr>>);
            static fn UpdateFallbacks_Injected(ptr: crate::System::IntPtr, fallbacks: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>);
            inst fn UpdateNativeTextSettings();
            inst fn _ctor() = ".ctor";
            inst fn get_clearDynamicDataOnBuild() -> bool;
            inst fn get_defaultColorGradientPresetsPath() -> __il::Gc<__il::Il2CppString>;
            inst fn get_defaultFontAsset() -> __il::Gc<crate::UnityEngine::TextCore::Text::FontAsset>;
            inst fn get_defaultFontAssetPath() -> __il::Gc<__il::Il2CppString>;
            inst fn get_defaultSpriteAsset() -> __il::Gc<crate::UnityEngine::TextCore::Text::SpriteAsset>;
            inst fn get_defaultSpriteAssetPath() -> __il::Gc<__il::Il2CppString>;
            inst fn get_defaultStyleSheet() -> __il::Gc<crate::UnityEngine::TextCore::Text::TextStyleSheet>;
            inst fn get_displayWarnings() -> bool;
            inst fn get_emojiFallbackTextAssets() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::TextCore::Text::TextAsset>>>;
            inst fn get_enableEmojiSupport() -> bool;
            inst fn get_fallbackFontAssets() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::TextCore::Text::FontAsset>>>;
            inst fn get_fallbackOSFontAssets() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::TextCore::Text::FontAsset>>>;
            inst fn get_fallbackSpriteAssets() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::TextCore::Text::SpriteAsset>>>;
            inst fn get_isFallbackOSFontAssetsInitialized() -> bool;
            inst fn get_lineBreakingRules() -> __il::Gc<crate::UnityEngine::TextCore::Text::UnicodeLineBreakingRules>;
            inst fn get_matchMaterialPreset() -> bool;
            inst fn get_missingCharacterUnicode() -> i32;
            inst fn get_missingSpriteCharacterUnicode() -> u32;
            inst fn get_nativeTextSettings() -> crate::System::IntPtr;
            static fn get_s_GlobalSpriteAsset() -> __il::Gc<crate::UnityEngine::TextCore::Text::SpriteAsset>;
            inst fn get_styleSheetsResourcePath() -> __il::Gc<__il::Il2CppString>;
            inst fn get_version() -> __il::Gc<__il::Il2CppString>;
            inst fn set_clearDynamicDataOnBuild(value: bool);
            inst fn set_defaultColorGradientPresetsPath(value: __il::Gc<__il::Il2CppString>);
            inst fn set_defaultFontAsset(value: __il::Gc<crate::UnityEngine::TextCore::Text::FontAsset>);
            inst fn set_defaultFontAssetPath(value: __il::Gc<__il::Il2CppString>);
            inst fn set_defaultSpriteAsset(value: __il::Gc<crate::UnityEngine::TextCore::Text::SpriteAsset>);
            inst fn set_defaultSpriteAssetPath(value: __il::Gc<__il::Il2CppString>);
            inst fn set_defaultStyleSheet(value: __il::Gc<crate::UnityEngine::TextCore::Text::TextStyleSheet>);
            inst fn set_displayWarnings(value: bool);
            inst fn set_emojiFallbackTextAssets(value: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::TextCore::Text::TextAsset>>>);
            inst fn set_enableEmojiSupport(value: bool);
            inst fn set_fallbackFontAssets(value: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::TextCore::Text::FontAsset>>>);
            inst fn set_fallbackSpriteAssets(value: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::TextCore::Text::SpriteAsset>>>);
            inst fn set_lineBreakingRules(value: __il::Gc<crate::UnityEngine::TextCore::Text::UnicodeLineBreakingRules>);
            inst fn set_matchMaterialPreset(value: bool);
            inst fn set_missingCharacterUnicode(value: i32);
            inst fn set_missingSpriteCharacterUnicode(value: u32);
            static fn set_s_GlobalSpriteAsset(value: __il::Gc<crate::UnityEngine::TextCore::Text::SpriteAsset>);
            inst fn set_styleSheetsResourcePath(value: __il::Gc<__il::Il2CppString>);
            inst fn set_version(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+TextCore+Text+TextSettings+FontReferenceMap")]
cordl_type! {
    #[il2cpp("UnityEngine.TextCore.Text", "TextSettings/FontReferenceMap", feature = "UnityEngine+TextCore+Text+TextSettings+FontReferenceMap")]
    struct TextSettings_FontReferenceMap {
        fields {
            pub font: __il::Gc<crate::UnityEngine::Font>,
            pub fontAsset: __il::Gc<crate::UnityEngine::TextCore::Text::FontAsset>,
        }
        methods {
            inst fn _ctor(font: __il::Gc<crate::UnityEngine::Font>, fontAsset: __il::Gc<crate::UnityEngine::TextCore::Text::FontAsset>) = ".ctor";
        }
    }
}
