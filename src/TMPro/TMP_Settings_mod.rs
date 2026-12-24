use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TMPro+TMP_Settings")]
cordl_type! {
    #[il2cpp("TMPro", "TMP_Settings", feature = "TMPro+TMP_Settings")]
    class TMP_Settings: crate::UnityEngine::ScriptableObject, marker = UnityObject {
        fields {
            pub assetVersion: __il::Gc<__il::Il2CppString>,
            pub m_TextWrappingMode: crate::TMPro::TextWrappingModes,
            pub m_enableKerning: bool,
            pub m_ActiveFontFeatures: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::TextCore::OTL_FeatureTag>>,
            pub m_enableExtraPadding: bool,
            pub m_enableTintAllSprites: bool,
            pub m_enableParseEscapeCharacters: bool,
            pub m_EnableRaycastTarget: bool,
            pub m_GetFontFeaturesAtRuntime: bool,
            pub m_missingGlyphCharacter: i32,
            pub m_ClearDynamicDataOnBuild: bool,
            pub m_warningsDisabled: bool,
            pub m_defaultFontAsset: __il::Gc<crate::TMPro::TMP_FontAsset>,
            pub m_defaultFontAssetPath: __il::Gc<__il::Il2CppString>,
            pub m_defaultFontSize: f32,
            pub m_defaultAutoSizeMinRatio: f32,
            pub m_defaultAutoSizeMaxRatio: f32,
            pub m_defaultTextMeshProTextContainerSize: crate::UnityEngine::Vector2,
            pub m_defaultTextMeshProUITextContainerSize: crate::UnityEngine::Vector2,
            pub m_autoSizeTextContainer: bool,
            pub m_IsTextObjectScaleStatic: bool,
            pub m_fallbackFontAssets: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::TMPro::TMP_FontAsset>>>,
            pub m_matchMaterialPreset: bool,
            pub m_HideSubTextObjects: bool,
            pub m_defaultSpriteAsset: __il::Gc<crate::TMPro::TMP_SpriteAsset>,
            pub m_defaultSpriteAssetPath: __il::Gc<__il::Il2CppString>,
            pub m_enableEmojiSupport: bool,
            pub m_MissingCharacterSpriteUnicode: u32,
            pub m_EmojiFallbackTextAssets: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::TMPro::TMP_Asset>>>,
            pub m_defaultColorGradientPresetsPath: __il::Gc<__il::Il2CppString>,
            pub m_defaultStyleSheet: __il::Gc<crate::TMPro::TMP_StyleSheet>,
            pub m_StyleSheetsResourcePath: __il::Gc<__il::Il2CppString>,
            pub m_leadingCharacters: __il::Gc<crate::UnityEngine::TextAsset>,
            pub m_followingCharacters: __il::Gc<crate::UnityEngine::TextAsset>,
            pub m_linebreakingRules: __il::Gc<crate::TMPro::TMP_Settings_LineBreakingTable>,
            pub m_UseModernHangulLineBreakingRules: bool,
        }
        types {
            #[cfg(feature = "TMPro+TMP_Settings+LineBreakingTable")]
            pub LineBreakingTable = crate::TMPro::TMP_Settings_LineBreakingTable;
        }
        methods {
            static fn GetCharacters(file: __il::Gc<crate::UnityEngine::TextAsset>) -> __il::Gc<crate::System::Collections::Generic::HashSet_1<u32>>;
            static fn GetFontAsset() -> __il::Gc<crate::TMPro::TMP_FontAsset>;
            static fn GetSettings() -> __il::Gc<crate::TMPro::TMP_Settings>;
            static fn GetSpriteAsset() -> __il::Gc<crate::TMPro::TMP_SpriteAsset>;
            static fn GetStyleSheet() -> __il::Gc<crate::TMPro::TMP_StyleSheet>;
            static fn LoadDefaultSettings() -> __il::Gc<crate::TMPro::TMP_Settings>;
            static fn LoadLinebreakingRules();
            ctor fn New();
            inst fn SetAssetVersion();
            inst fn _ctor() = ".ctor";
            static fn get_autoSizeTextContainer() -> bool;
            static fn get_clearDynamicDataOnBuild() -> bool;
            static fn get_defaultColorGradientPresetsPath() -> __il::Gc<__il::Il2CppString>;
            static fn get_defaultFontAsset() -> __il::Gc<crate::TMPro::TMP_FontAsset>;
            static fn get_defaultFontAssetPath() -> __il::Gc<__il::Il2CppString>;
            static fn get_defaultFontSize() -> f32;
            static fn get_defaultSpriteAsset() -> __il::Gc<crate::TMPro::TMP_SpriteAsset>;
            static fn get_defaultSpriteAssetPath() -> __il::Gc<__il::Il2CppString>;
            static fn get_defaultStyleSheet() -> __il::Gc<crate::TMPro::TMP_StyleSheet>;
            static fn get_defaultTextAutoSizingMaxRatio() -> f32;
            static fn get_defaultTextAutoSizingMinRatio() -> f32;
            static fn get_defaultTextMeshProTextContainerSize() -> crate::UnityEngine::Vector2;
            static fn get_defaultTextMeshProUITextContainerSize() -> crate::UnityEngine::Vector2;
            static fn get_emojiFallbackTextAssets() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::TMPro::TMP_Asset>>>;
            static fn get_enableEmojiSupport() -> bool;
            static fn get_enableExtraPadding() -> bool;
            static fn get_enableKerning() -> bool;
            static fn get_enableParseEscapeCharacters() -> bool;
            static fn get_enableRaycastTarget() -> bool;
            static fn get_enableTintAllSprites() -> bool;
            static fn get_fallbackFontAssets() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::TMPro::TMP_FontAsset>>>;
            static fn get_followingCharacters() -> __il::Gc<crate::UnityEngine::TextAsset>;
            static fn get_fontFeatures() -> __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::TextCore::OTL_FeatureTag>>;
            static fn get_getFontFeaturesAtRuntime() -> bool;
            static fn get_hideSubTextObjects() -> bool;
            static fn get_instance() -> __il::Gc<crate::TMPro::TMP_Settings>;
            static fn get_isTMPSettingsNull() -> bool;
            static fn get_isTextObjectScaleStatic() -> bool;
            static fn get_leadingCharacters() -> __il::Gc<crate::UnityEngine::TextAsset>;
            static fn get_linebreakingRules() -> __il::Gc<crate::TMPro::TMP_Settings_LineBreakingTable>;
            static fn get_matchMaterialPreset() -> bool;
            static fn get_missingCharacterSpriteUnicode() -> u32;
            static fn get_missingGlyphCharacter() -> i32;
            static fn get_styleSheetsResourcePath() -> __il::Gc<__il::Il2CppString>;
            static fn get_textWrappingMode() -> crate::TMPro::TextWrappingModes;
            static fn get_useModernHangulLineBreakingRules() -> bool;
            static fn get_version() -> __il::Gc<__il::Il2CppString>;
            static fn get_warningsDisabled() -> bool;
            static fn set_defaultFontAsset(value: __il::Gc<crate::TMPro::TMP_FontAsset>);
            static fn set_defaultSpriteAsset(value: __il::Gc<crate::TMPro::TMP_SpriteAsset>);
            static fn set_defaultStyleSheet(value: __il::Gc<crate::TMPro::TMP_StyleSheet>);
            static fn set_emojiFallbackTextAssets(value: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::TMPro::TMP_Asset>>>);
            static fn set_enableEmojiSupport(value: bool);
            static fn set_fallbackFontAssets(value: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::TMPro::TMP_FontAsset>>>);
            static fn set_isTextObjectScaleStatic(value: bool);
            static fn set_missingCharacterSpriteUnicode(value: u32);
            static fn set_missingGlyphCharacter(value: i32);
            static fn set_useModernHangulLineBreakingRules(value: bool);
        }
    }
}
#[cfg(feature = "cordl_class_TMPro+TMP_Settings+LineBreakingTable")]
cordl_type! {
    #[il2cpp("TMPro", "TMP_Settings/LineBreakingTable", feature = "TMPro+TMP_Settings+LineBreakingTable")]
    class TMP_Settings_LineBreakingTable: __il::Il2CppObject {
        fields {
            pub leadingCharacters: __il::Gc<crate::System::Collections::Generic::HashSet_1<u32>>,
            pub followingCharacters: __il::Gc<crate::System::Collections::Generic::HashSet_1<u32>>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
