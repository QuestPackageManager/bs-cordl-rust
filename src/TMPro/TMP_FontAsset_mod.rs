use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TMPro+TMP_FontAsset")]
cordl_type! {
    #[il2cpp("TMPro", "TMP_FontAsset", feature = "TMPro+TMP_FontAsset")]
    class TMP_FontAsset: crate::TMPro::TMP_Asset, marker = UnityObject {
        fields {
            pub m_SourceFontFileGUID: __il::Gc<__il::Il2CppString>,
            pub m_CreationSettings: crate::TMPro::FontAssetCreationSettings,
            pub m_SourceFontFile: __il::Gc<crate::UnityEngine::Font>,
            pub m_SourceFontFilePath: __il::Gc<__il::Il2CppString>,
            pub m_AtlasPopulationMode: crate::TMPro::AtlasPopulationMode,
            pub InternalDynamicOS: bool,
            pub m_FamilyNameHashCode: i32,
            pub m_StyleNameHashCode: i32,
            pub m_GlyphTable: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::TextCore::Glyph>>>,
            pub m_GlyphLookupDictionary: __il::Gc<crate::System::Collections::Generic::Dictionary_2<u32, __il::Gc<crate::UnityEngine::TextCore::Glyph>>>,
            pub m_CharacterTable: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::TMPro::TMP_Character>>>,
            pub m_CharacterLookupDictionary: __il::Gc<crate::System::Collections::Generic::Dictionary_2<u32, __il::Gc<crate::TMPro::TMP_Character>>>,
            pub m_AtlasTexture: __il::Gc<crate::UnityEngine::Texture2D>,
            pub m_AtlasTextures: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Texture2D>>>,
            pub m_AtlasTextureIndex: i32,
            pub m_IsMultiAtlasTexturesEnabled: bool,
            pub m_GetFontFeatures: bool,
            pub m_ClearDynamicDataOnBuild: bool,
            pub m_AtlasWidth: i32,
            pub m_AtlasHeight: i32,
            pub m_AtlasPadding: i32,
            pub m_AtlasRenderMode: crate::UnityEngine::TextCore::LowLevel::GlyphRenderMode,
            pub m_UsedGlyphRects: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::TextCore::GlyphRect>>,
            pub m_FreeGlyphRects: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::TextCore::GlyphRect>>,
            pub m_FontFeatureTable: __il::Gc<crate::TMPro::TMP_FontFeatureTable>,
            pub m_ShouldReimportFontFeatures: bool,
            pub m_FallbackFontAssetTable: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::TMPro::TMP_FontAsset>>>,
            pub m_FontWeightTable: __il::Gc<__il::Il2CppArray<crate::TMPro::TMP_FontWeightPair>>,
            pub fontWeights: __il::Gc<__il::Il2CppArray<crate::TMPro::TMP_FontWeightPair>>,
            pub normalStyle: f32,
            pub normalSpacingOffset: f32,
            pub boldStyle: f32,
            pub boldSpacing: f32,
            pub italicStyle: u8,
            pub tabSize: u8,
            pub IsFontAssetLookupTablesDirty: bool,
            pub m_fontInfo: __il::Gc<crate::TMPro::FaceInfo_Legacy>,
            pub m_glyphInfoList: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::TMPro::TMP_Glyph>>>,
            pub m_KerningTable: __il::Gc<crate::TMPro::KerningTable>,
            pub fallbackFontAssets: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::TMPro::TMP_FontAsset>>>,
            pub atlas: __il::Gc<crate::UnityEngine::Texture2D>,
            pub m_GlyphsToRender: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::TextCore::Glyph>>>,
            pub m_GlyphsRendered: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::TextCore::Glyph>>>,
            pub m_GlyphIndexList: __il::Gc<crate::System::Collections::Generic::List_1<u32>>,
            pub m_GlyphIndexListNewlyAdded: __il::Gc<crate::System::Collections::Generic::List_1<u32>>,
            pub m_GlyphsToAdd: __il::Gc<crate::System::Collections::Generic::List_1<u32>>,
            pub m_GlyphsToAddLookup: __il::Gc<crate::System::Collections::Generic::HashSet_1<u32>>,
            pub m_CharactersToAdd: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::TMPro::TMP_Character>>>,
            pub m_CharactersToAddLookup: __il::Gc<crate::System::Collections::Generic::HashSet_1<u32>>,
            pub s_MissingCharacterList: __il::Gc<crate::System::Collections::Generic::List_1<u32>>,
            pub m_MissingUnicodesFromFontFile: __il::Gc<crate::System::Collections::Generic::HashSet_1<u32>>,
        }
        methods {
            inst fn AddCharacterToLookupCache(unicode: u32, character: __il::Gc<crate::TMPro::TMP_Character>, fontStyle: crate::TMPro::FontStyles, fontWeight: crate::TMPro::FontWeight, isAlternativeTypeface: bool);
            inst fn AddGlyphInternal(glyphIndex: u32) -> bool;
            inst fn AddLigatureSubstitutionRecords(records: __il::Gc<__il::Il2CppArray<crate::UnityEngine::TextCore::LowLevel::LigatureSubstitutionRecord>>);
            inst fn AddMarkToBaseAdjustmentRecords(records: __il::Gc<__il::Il2CppArray<crate::UnityEngine::TextCore::LowLevel::MarkToBaseAdjustmentRecord>>);
            inst fn AddMarkToMarkAdjustmentRecords(records: __il::Gc<__il::Il2CppArray<crate::UnityEngine::TextCore::LowLevel::MarkToMarkAdjustmentRecord>>);
            inst fn AddPairAdjustmentRecords(records: __il::Gc<__il::Il2CppArray<crate::UnityEngine::TextCore::LowLevel::GlyphPairAdjustmentRecord>>);
            inst fn AddSynthesizedCharacter(unicode: u32, isFontFaceLoaded: bool, addImmediately: bool);
            inst fn AddSynthesizedCharactersAndFaceMetrics();
            inst fn ClearAtlasTextures(setAtlasSizeToZero: bool);
            inst fn ClearCharacterAndGlyphTables();
            inst fn ClearCharacterAndGlyphTablesInternal();
            inst fn ClearFallbackCharacterTable();
            inst fn ClearFontAssetData(setAtlasSizeToZero: bool);
            inst fn ClearFontFeaturesInternal();
            inst fn ClearFontFeaturesTables();
            inst fn CopyListDataToArray<T>(srcList: __il::Gc<crate::System::Collections::Generic::List_1<T>>, dstArray: __il::ByRefMut<__il::Gc<__il::Il2CppArray<T>>>);
            static fn CreateFontAssetInstance(font: __il::Gc<crate::UnityEngine::Font>, atlasPadding: i32, renderMode: crate::UnityEngine::TextCore::LowLevel::GlyphRenderMode, atlasWidth: i32, atlasHeight: i32, atlasPopulationMode: crate::TMPro::AtlasPopulationMode, enableMultiAtlasSupport: bool) -> __il::Gc<crate::TMPro::TMP_FontAsset>;
            static fn CreateFontAsset_Font3(font: __il::Gc<crate::UnityEngine::Font>) -> __il::Gc<crate::TMPro::TMP_FontAsset> = "CreateFontAsset";
            static fn CreateFontAsset_Font_i32_i32_GlyphRenderMode_i32_i32_AtlasPopulationMode__cordl_bool4(font: __il::Gc<crate::UnityEngine::Font>, samplingPointSize: i32, atlasPadding: i32, renderMode: crate::UnityEngine::TextCore::LowLevel::GlyphRenderMode, atlasWidth: i32, atlasHeight: i32, atlasPopulationMode: crate::TMPro::AtlasPopulationMode, enableMultiAtlasSupport: bool) -> __il::Gc<crate::TMPro::TMP_FontAsset> = "CreateFontAsset";
            static fn CreateFontAsset_Font_i32_i32_i32_GlyphRenderMode_i32_i32_AtlasPopulationMode__cordl_bool5(font: __il::Gc<crate::UnityEngine::Font>, faceIndex: i32, samplingPointSize: i32, atlasPadding: i32, renderMode: crate::UnityEngine::TextCore::LowLevel::GlyphRenderMode, atlasWidth: i32, atlasHeight: i32, atlasPopulationMode: crate::TMPro::AtlasPopulationMode, enableMultiAtlasSupport: bool) -> __il::Gc<crate::TMPro::TMP_FontAsset> = "CreateFontAsset";
            static fn CreateFontAsset_Il2CppString_Il2CppString_i32_0(familyName: __il::Gc<__il::Il2CppString>, styleName: __il::Gc<__il::Il2CppString>, pointSize: i32) -> __il::Gc<crate::TMPro::TMP_FontAsset> = "CreateFontAsset";
            static fn CreateFontAsset_Il2CppString_i32_i32_i32_GlyphRenderMode_i32_i32_1(fontFilePath: __il::Gc<__il::Il2CppString>, faceIndex: i32, samplingPointSize: i32, atlasPadding: i32, renderMode: crate::UnityEngine::TextCore::LowLevel::GlyphRenderMode, atlasWidth: i32, atlasHeight: i32) -> __il::Gc<crate::TMPro::TMP_FontAsset> = "CreateFontAsset";
            static fn CreateFontAsset_Il2CppString_i32_i32_i32_GlyphRenderMode_i32_i32_AtlasPopulationMode__cordl_bool2(fontFilePath: __il::Gc<__il::Il2CppString>, faceIndex: i32, samplingPointSize: i32, atlasPadding: i32, renderMode: crate::UnityEngine::TextCore::LowLevel::GlyphRenderMode, atlasWidth: i32, atlasHeight: i32, atlasPopulationMode: crate::TMPro::AtlasPopulationMode, enableMultiAtlasSupport: bool) -> __il::Gc<crate::TMPro::TMP_FontAsset> = "CreateFontAsset";
            inst fn DestroyAtlasTextures();
            static fn GetCharacters(fontAsset: __il::Gc<crate::TMPro::TMP_FontAsset>) -> __il::Gc<__il::Il2CppString>;
            static fn GetCharactersArray(fontAsset: __il::Gc<crate::TMPro::TMP_FontAsset>) -> __il::Gc<__il::Il2CppArray<i32>>;
            inst fn GetGlyphIndex(unicode: u32) -> u32;
            inst fn GetGlyphVariantIndex(unicode: u32, variantSelectorUnicode: u32) -> u32;
            inst fn HasCharacter_Il2CppChar__cordl_bool__cordl_bool1(character: __il::Il2CppChar, searchFallbacks: bool, tryAddCharacter: bool) -> bool = "HasCharacter";
            inst fn HasCharacter_Internal(character: u32, searchFallbacks: bool, tryAddCharacter: bool) -> bool;
            inst fn HasCharacter_i32_0(character: i32) -> bool = "HasCharacter";
            inst fn HasCharacters_ByRefMut0(text: __il::Gc<__il::Il2CppString>, missingCharacters: __il::ByRefMut<__il::Gc<crate::System::Collections::Generic::List_1<__il::Il2CppChar>>>) -> bool = "HasCharacters";
            inst fn HasCharacters_ByRefMut__cordl_bool__cordl_bool1(text: __il::Gc<__il::Il2CppString>, missingCharacters: __il::ByRefMut<__il::Gc<__il::Il2CppArray<u32>>>, searchFallbacks: bool, tryAddCharacter: bool) -> bool = "HasCharacters";
            inst fn HasCharacters_Il2CppString2(text: __il::Gc<__il::Il2CppString>) -> bool = "HasCharacters";
            inst fn ImportFontFeatures();
            inst fn InitializeCharacterLookupDictionary();
            inst fn InitializeDictionaryLookupTables();
            inst fn InitializeGlyphLookupDictionary();
            inst fn InitializeGlyphPaidAdjustmentRecordsLookupDictionary();
            inst fn InitializeLigatureSubstitutionLookupDictionary();
            inst fn InitializeMarkToBaseAdjustmentRecordsLookupDictionary();
            inst fn InitializeMarkToMarkAdjustmentRecordsLookupDictionary();
            inst fn LoadFontFace() -> crate::UnityEngine::TextCore::LowLevel::FontEngineError;
            ctor fn New();
            inst fn OnDestroy();
            inst fn ReadFontAssetDefinition();
            static fn RegisterAtlasTextureForApply(texture: __il::Gc<crate::UnityEngine::Texture2D>);
            inst fn RegisterCallbackInstance(instance: __il::Gc<crate::TMPro::TMP_FontAsset>);
            static fn RegisterFontAssetForFontFeatureUpdate(fontAsset: __il::Gc<crate::TMPro::TMP_FontAsset>);
            inst fn SetupNewAtlasTexture();
            inst fn SortAllTables();
            inst fn SortCharacterTable();
            inst fn SortFontFeatureTable();
            inst fn SortGlyphTable();
            inst fn TryAddCharacterInternal(unicode: u32, character: __il::ByRefMut<__il::Gc<crate::TMPro::TMP_Character>>) -> bool;
            inst fn TryAddCharacters_Il2CppArray_ByRefMut__cordl_bool1(unicodes: __il::Gc<__il::Il2CppArray<u32>>, missingUnicodes: __il::ByRefMut<__il::Gc<__il::Il2CppArray<u32>>>, includeFontFeatures: bool) -> bool = "TryAddCharacters";
            inst fn TryAddCharacters_Il2CppArray__cordl_bool0(unicodes: __il::Gc<__il::Il2CppArray<u32>>, includeFontFeatures: bool) -> bool = "TryAddCharacters";
            inst fn TryAddCharacters_Il2CppString_ByRefMut__cordl_bool3(characters: __il::Gc<__il::Il2CppString>, missingCharacters: __il::ByRefMut<__il::Gc<__il::Il2CppString>>, includeFontFeatures: bool) -> bool = "TryAddCharacters";
            inst fn TryAddCharacters_Il2CppString__cordl_bool2(characters: __il::Gc<__il::Il2CppString>, includeFontFeatures: bool) -> bool = "TryAddCharacters";
            inst fn TryAddGlyphInternal(glyphIndex: u32, glyph: __il::ByRefMut<__il::Gc<crate::UnityEngine::TextCore::Glyph>>) -> bool;
            inst fn TryAddGlyphsToAtlasTextures();
            inst fn TryAddGlyphsToNewAtlasTexture() -> bool;
            inst fn TryGetCharacter_and_QueueRenderToTexture(unicode: u32, character: __il::ByRefMut<__il::Gc<crate::TMPro::TMP_Character>>) -> bool;
            inst fn UpdateAtlasTexture();
            static fn UpdateAtlasTexturesInQueue();
            inst fn UpdateDiacriticalMarkAdjustmentRecords();
            inst fn UpdateFontAssetData();
            static fn UpdateFontAssetsInUpdateQueue();
            static fn UpdateFontFeaturesForFontAssetsInQueue();
            inst fn UpdateFontFeaturesForNewlyAddedGlyphs();
            inst fn UpdateGPOSFontFeaturesForNewlyAddedGlyphs();
            inst fn UpdateGSUBFontFeaturesForNewGlyphIndex(glyphIndex: u32);
            inst fn UpdateGlyphAdjustmentRecords_0() = "UpdateGlyphAdjustmentRecords";
            inst fn UpdateGlyphAdjustmentRecords_Il2CppArray1(glyphIndexes: __il::Gc<__il::Il2CppArray<u32>>) = "UpdateGlyphAdjustmentRecords";
            inst fn UpdateLigatureSubstitutionRecords();
            inst fn UpgradeGlyphAdjustmentTableToFontFeatureTable();
            inst fn _ctor() = ".ctor";
            inst fn get_atlasHeight() -> i32;
            inst fn get_atlasPadding() -> i32;
            inst fn get_atlasPopulationMode() -> crate::TMPro::AtlasPopulationMode;
            inst fn get_atlasRenderMode() -> crate::UnityEngine::TextCore::LowLevel::GlyphRenderMode;
            inst fn get_atlasTexture() -> __il::Gc<crate::UnityEngine::Texture2D>;
            inst fn get_atlasTextureCount() -> i32;
            inst fn get_atlasTextures() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Texture2D>>>;
            inst fn get_atlasWidth() -> i32;
            inst fn get_characterLookupTable() -> __il::Gc<crate::System::Collections::Generic::Dictionary_2<u32, __il::Gc<crate::TMPro::TMP_Character>>>;
            inst fn get_characterTable() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::TMPro::TMP_Character>>>;
            inst fn get_clearDynamicDataOnBuild() -> bool;
            inst fn get_creationSettings() -> crate::TMPro::FontAssetCreationSettings;
            inst fn get_fallbackFontAssetTable() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::TMPro::TMP_FontAsset>>>;
            inst fn get_familyNameHashCode() -> i32;
            inst fn get_fontFeatureTable() -> __il::Gc<crate::TMPro::TMP_FontFeatureTable>;
            inst fn get_fontInfo() -> __il::Gc<crate::TMPro::FaceInfo_Legacy>;
            inst fn get_fontWeightTable() -> __il::Gc<__il::Il2CppArray<crate::TMPro::TMP_FontWeightPair>>;
            inst fn get_freeGlyphRects() -> __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::TextCore::GlyphRect>>;
            inst fn get_getFontFeatures() -> bool;
            inst fn get_glyphLookupTable() -> __il::Gc<crate::System::Collections::Generic::Dictionary_2<u32, __il::Gc<crate::UnityEngine::TextCore::Glyph>>>;
            inst fn get_glyphTable() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::TextCore::Glyph>>>;
            inst fn get_isMultiAtlasTexturesEnabled() -> bool;
            inst fn get_sourceFontFile() -> __il::Gc<crate::UnityEngine::Font>;
            inst fn get_styleNameHashCode() -> i32;
            inst fn get_usedGlyphRects() -> __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::TextCore::GlyphRect>>;
            inst fn set_atlasHeight(value: i32);
            inst fn set_atlasPadding(value: i32);
            inst fn set_atlasPopulationMode(value: crate::TMPro::AtlasPopulationMode);
            inst fn set_atlasRenderMode(value: crate::UnityEngine::TextCore::LowLevel::GlyphRenderMode);
            inst fn set_atlasTextures(value: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Texture2D>>>);
            inst fn set_atlasWidth(value: i32);
            inst fn set_characterTable(value: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::TMPro::TMP_Character>>>);
            inst fn set_clearDynamicDataOnBuild(value: bool);
            inst fn set_creationSettings(value: crate::TMPro::FontAssetCreationSettings);
            inst fn set_fallbackFontAssetTable(value: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::TMPro::TMP_FontAsset>>>);
            inst fn set_familyNameHashCode(value: i32);
            inst fn set_fontFeatureTable(value: __il::Gc<crate::TMPro::TMP_FontFeatureTable>);
            inst fn set_fontWeightTable(value: __il::Gc<__il::Il2CppArray<crate::TMPro::TMP_FontWeightPair>>);
            inst fn set_freeGlyphRects(value: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::TextCore::GlyphRect>>);
            inst fn set_getFontFeatures(value: bool);
            inst fn set_glyphTable(value: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::TextCore::Glyph>>>);
            inst fn set_isMultiAtlasTexturesEnabled(value: bool);
            inst fn set_sourceFontFile(value: __il::Gc<crate::UnityEngine::Font>);
            inst fn set_styleNameHashCode(value: i32);
            inst fn set_usedGlyphRects(value: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::TextCore::GlyphRect>>);
        }
    }
}
