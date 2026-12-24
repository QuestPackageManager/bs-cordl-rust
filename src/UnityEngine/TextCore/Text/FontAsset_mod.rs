use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+TextCore+Text+FontAsset")]
cordl_type! {
    #[il2cpp("UnityEngine.TextCore.Text", "FontAsset", feature = "UnityEngine+TextCore+Text+FontAsset")]
    class FontAsset: crate::UnityEngine::TextCore::Text::TextAsset, marker = UnityObject {
        fields {
            pub m_SourceFontFileGUID: __il::Gc<__il::Il2CppString>,
            pub m_fontAssetCreationEditorSettings: crate::UnityEngine::TextCore::Text::FontAssetCreationEditorSettings,
            pub m_SourceFontFile: __il::Gc<crate::UnityEngine::Font>,
            pub m_SourceFontFilePath: __il::Gc<__il::Il2CppString>,
            pub m_AtlasPopulationMode: crate::UnityEngine::TextCore::Text::AtlasPopulationMode,
            pub InternalDynamicOS: bool,
            pub IsEditorFont: bool,
            pub m_FaceInfo: crate::UnityEngine::TextCore::FaceInfo,
            pub m_FamilyNameHashCode: i32,
            pub m_StyleNameHashCode: i32,
            pub m_GlyphTable: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::TextCore::Glyph>>>,
            pub m_GlyphLookupDictionary: __il::Gc<crate::System::Collections::Generic::Dictionary_2<u32, __il::Gc<crate::UnityEngine::TextCore::Glyph>>>,
            pub m_CharacterTable: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::TextCore::Text::Character>>>,
            pub m_CharacterLookupDictionary: __il::Gc<crate::System::Collections::Generic::Dictionary_2<u32, __il::Gc<crate::UnityEngine::TextCore::Text::Character>>>,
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
            pub m_FontFeatureTable: __il::Gc<crate::UnityEngine::TextCore::Text::FontFeatureTable>,
            pub m_ShouldReimportFontFeatures: bool,
            pub m_FallbackFontAssetTable: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::TextCore::Text::FontAsset>>>,
            pub m_FontWeightTable: __il::Gc<__il::Il2CppArray<crate::UnityEngine::TextCore::Text::FontWeightPair>>,
            pub m_RegularStyleWeight: f32,
            pub m_RegularStyleSpacing: f32,
            pub m_BoldStyleWeight: f32,
            pub m_BoldStyleSpacing: f32,
            pub m_ItalicStyleSlant: u8,
            pub m_TabMultiple: u8,
            pub IsFontAssetLookupTablesDirty: bool,
            pub m_NativeFontAsset: crate::System::IntPtr,
            pub m_GlyphsToRender: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::TextCore::Glyph>>>,
            pub m_GlyphsRendered: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::TextCore::Glyph>>>,
            pub m_GlyphIndexList: __il::Gc<crate::System::Collections::Generic::List_1<u32>>,
            pub m_GlyphIndexListNewlyAdded: __il::Gc<crate::System::Collections::Generic::List_1<u32>>,
            pub m_GlyphsToAdd: __il::Gc<crate::System::Collections::Generic::List_1<u32>>,
            pub m_GlyphsToAddLookup: __il::Gc<crate::System::Collections::Generic::HashSet_1<u32>>,
            pub m_CharactersToAdd: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::TextCore::Text::Character>>>,
            pub m_CharactersToAddLookup: __il::Gc<crate::System::Collections::Generic::HashSet_1<u32>>,
            pub s_MissingCharacterList: __il::Gc<crate::System::Collections::Generic::List_1<u32>>,
            pub m_MissingUnicodesFromFontFile: __il::Gc<crate::System::Collections::Generic::HashSet_1<u32>>,
            pub m_VariantGlyphIndexes: __il::Gc<crate::System::Collections::Generic::Dictionary_2<crate::System::ValueTuple_2<u32, u32>, u32>>,
            pub m_IsClone: bool,
        }
        methods {
            inst fn AddCharacterToLookupCache_FontStyles_TextFontWeight1(unicode: u32, character: __il::Gc<crate::UnityEngine::TextCore::Text::Character>, fontStyle: crate::UnityEngine::TextCore::Text::FontStyles, fontWeight: crate::UnityEngine::TextCore::Text::TextFontWeight) = "AddCharacterToLookupCache";
            inst fn AddCharacterToLookupCache_u32_Character0(unicode: u32, character: __il::Gc<crate::UnityEngine::TextCore::Text::Character>) = "AddCharacterToLookupCache";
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
            inst fn ClearFontFeaturesTables();
            inst fn ContainsCharacterInLookupCache(unicode: u32, fontStyle: crate::UnityEngine::TextCore::Text::FontStyles, fontWeight: crate::UnityEngine::TextCore::Text::TextFontWeight) -> bool;
            static fn Create(faceInfo: crate::UnityEngine::TextCore::FaceInfo, sourceFontFile: __il::Gc<crate::UnityEngine::Font>, sourceFont_EditorRef: __il::Gc<crate::UnityEngine::Font>, sourceFontFilePath: __il::Gc<__il::Il2CppString>, fontEntityId: crate::UnityEngine::EntityId, fallbacks: __il::Gc<__il::Il2CppArray<crate::System::IntPtr>>, weightFallbacks: __il::Gc<__il::Il2CppArray<crate::System::IntPtr>>, italicFallbacks: __il::Gc<__il::Il2CppArray<crate::System::IntPtr>>, renderMode: crate::UnityEngine::TextCore::LowLevel::GlyphRenderMode, italicSlant: u8, boldWeight: f32, boldSpacing: i32, managedObject: crate::System::IntPtr) -> crate::System::IntPtr;
            inst fn CreateCharacterAndAddToCache(unicode: u32, glyph: __il::Gc<crate::UnityEngine::TextCore::Glyph>, fontStyle: crate::UnityEngine::TextCore::Text::FontStyles, fontWeight: crate::UnityEngine::TextCore::Text::TextFontWeight) -> __il::Gc<crate::UnityEngine::TextCore::Text::Character>;
            inst fn CreateCompositeKey(unicode: u32, fontStyle: crate::UnityEngine::TextCore::Text::FontStyles, fontWeight: crate::UnityEngine::TextCore::Text::TextFontWeight) -> u32;
            static fn CreateFontAssetFromFamilyName(familyName: __il::Gc<__il::Il2CppString>, pointSize: i32) -> __il::Gc<crate::UnityEngine::TextCore::Text::FontAsset>;
            static fn CreateFontAssetInstance(font: __il::Gc<crate::UnityEngine::Font>, atlasPadding: i32, renderMode: crate::UnityEngine::TextCore::LowLevel::GlyphRenderMode, atlasWidth: i32, atlasHeight: i32, atlasPopulationMode: crate::UnityEngine::TextCore::Text::AtlasPopulationMode, enableMultiAtlasSupport: bool) -> __il::Gc<crate::UnityEngine::TextCore::Text::FontAsset>;
            static fn CreateFontAssetInternal(familyName: __il::Gc<__il::Il2CppString>, styleName: __il::Gc<__il::Il2CppString>, pointSize: i32) -> __il::Gc<crate::UnityEngine::TextCore::Text::FontAsset>;
            static fn CreateFontAssetOSFallbackList(fallbacksFamilyNames: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, pointSize: i32) -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::TextCore::Text::FontAsset>>>;
            static fn CreateFontAssetWithOSFallbackList(fallbacksFamilyNames: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, pointSize: i32) -> __il::Gc<crate::UnityEngine::TextCore::Text::FontAsset>;
            static fn CreateFontAsset_Font4(font: __il::Gc<crate::UnityEngine::Font>) -> __il::Gc<crate::UnityEngine::TextCore::Text::FontAsset> = "CreateFontAsset";
            static fn CreateFontAsset_Font_i32_i32_GlyphRenderMode_i32_i32_AtlasPopulationMode__cordl_bool5(font: __il::Gc<crate::UnityEngine::Font>, samplingPointSize: i32, atlasPadding: i32, renderMode: crate::UnityEngine::TextCore::LowLevel::GlyphRenderMode, atlasWidth: i32, atlasHeight: i32, atlasPopulationMode: crate::UnityEngine::TextCore::Text::AtlasPopulationMode, enableMultiAtlasSupport: bool) -> __il::Gc<crate::UnityEngine::TextCore::Text::FontAsset> = "CreateFontAsset";
            static fn CreateFontAsset_Font_i32_i32_i32_GlyphRenderMode_i32_i32_AtlasPopulationMode__cordl_bool6(font: __il::Gc<crate::UnityEngine::Font>, faceIndex: i32, samplingPointSize: i32, atlasPadding: i32, renderMode: crate::UnityEngine::TextCore::LowLevel::GlyphRenderMode, atlasWidth: i32, atlasHeight: i32, atlasPopulationMode: crate::UnityEngine::TextCore::Text::AtlasPopulationMode, enableMultiAtlasSupport: bool) -> __il::Gc<crate::UnityEngine::TextCore::Text::FontAsset> = "CreateFontAsset";
            static fn CreateFontAsset_Il2CppString_Il2CppString_i32_0(familyName: __il::Gc<__il::Il2CppString>, styleName: __il::Gc<__il::Il2CppString>, pointSize: i32) -> __il::Gc<crate::UnityEngine::TextCore::Text::FontAsset> = "CreateFontAsset";
            static fn CreateFontAsset_Il2CppString_Il2CppString_i32_i32_GlyphRenderMode1(familyName: __il::Gc<__il::Il2CppString>, styleName: __il::Gc<__il::Il2CppString>, pointSize: i32, padding: i32, renderMode: crate::UnityEngine::TextCore::LowLevel::GlyphRenderMode) -> __il::Gc<crate::UnityEngine::TextCore::Text::FontAsset> = "CreateFontAsset";
            static fn CreateFontAsset_Il2CppString_i32_i32_i32_GlyphRenderMode_i32_i32_2(fontFilePath: __il::Gc<__il::Il2CppString>, faceIndex: i32, samplingPointSize: i32, atlasPadding: i32, renderMode: crate::UnityEngine::TextCore::LowLevel::GlyphRenderMode, atlasWidth: i32, atlasHeight: i32) -> __il::Gc<crate::UnityEngine::TextCore::Text::FontAsset> = "CreateFontAsset";
            static fn CreateFontAsset_Il2CppString_i32_i32_i32_GlyphRenderMode_i32_i32_AtlasPopulationMode__cordl_bool3(fontFilePath: __il::Gc<__il::Il2CppString>, faceIndex: i32, samplingPointSize: i32, atlasPadding: i32, renderMode: crate::UnityEngine::TextCore::LowLevel::GlyphRenderMode, atlasWidth: i32, atlasHeight: i32, atlasPopulationMode: crate::UnityEngine::TextCore::Text::AtlasPopulationMode, enableMultiAtlasSupport: bool) -> __il::Gc<crate::UnityEngine::TextCore::Text::FontAsset> = "CreateFontAsset";
            static fn CreateHbFaceIfNeeded();
            static fn Create_Injected(faceInfo: __il::ByRef<crate::UnityEngine::TextCore::FaceInfo>, sourceFontFile: crate::System::IntPtr, sourceFont_EditorRef: crate::System::IntPtr, sourceFontFilePath: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, fontEntityId: __il::ByRef<crate::UnityEngine::EntityId>, fallbacks: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, weightFallbacks: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, italicFallbacks: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, renderMode: crate::UnityEngine::TextCore::LowLevel::GlyphRenderMode, italicSlant: u8, boldWeight: f32, boldSpacing: i32, managedObject: crate::System::IntPtr) -> crate::System::IntPtr;
            static fn Destroy(ptr: crate::System::IntPtr, managedObject: crate::System::IntPtr);
            inst fn DestroyAtlasTextures();
            static fn EnsureAdditionalCapacity_Dictionary_2_1<TKey, TValue>(container: __il::Gc<crate::System::Collections::Generic::Dictionary_2<TKey, TValue>>, additionalCapacity: i32) = "EnsureAdditionalCapacity";
            static fn EnsureAdditionalCapacity_List_1_0<T>(container: __il::Gc<crate::System::Collections::Generic::List_1<T>>, additionalCapacity: i32) = "EnsureAdditionalCapacity";
            inst fn EnsureNativeFontAssetIsCreated();
            inst fn GetCharacterInLookupCache(unicode: u32, fontStyle: crate::UnityEngine::TextCore::Text::FontStyles, fontWeight: crate::UnityEngine::TextCore::Text::TextFontWeight, character: __il::ByRefMut<__il::Gc<crate::UnityEngine::TextCore::Text::Character>>) -> bool;
            static fn GetCharacters(fontAsset: __il::Gc<crate::UnityEngine::TextCore::Text::FontAsset>) -> __il::Gc<__il::Il2CppString>;
            static fn GetCharactersArray(fontAsset: __il::Gc<crate::UnityEngine::TextCore::Text::FontAsset>) -> __il::Gc<__il::Il2CppArray<i32>>;
            inst fn GetFallbacks() -> __il::Gc<__il::Il2CppArray<crate::System::IntPtr>>;
            inst fn GetGlyphInCache(glyphID: u32) -> __il::Gc<crate::UnityEngine::TextCore::Glyph>;
            inst fn GetGlyphIndex_ByRefMut1(unicode: u32, success: __il::ByRefMut<bool>) -> u32 = "GetGlyphIndex";
            inst fn GetGlyphIndex_u32_0(unicode: u32) -> u32 = "GetGlyphIndex";
            inst fn GetGlyphVariantIndex(unicode: u32, variantSelectorUnicode: u32) -> u32;
            inst fn GetWeightFallbacks() -> crate::System::ValueTuple_2<__il::Gc<__il::Il2CppArray<crate::System::IntPtr>>, __il::Gc<__il::Il2CppArray<crate::System::IntPtr>>>;
            inst fn HasCharacterWithStyle_Internal(character: u32, fontStyle: crate::UnityEngine::TextCore::Text::FontStyles, fontWeight: crate::UnityEngine::TextCore::Text::TextFontWeight, searchFallbacks: bool, tryAddCharacter: bool) -> bool;
            inst fn HasCharacter_Il2CppChar__cordl_bool__cordl_bool1(character: __il::Il2CppChar, searchFallbacks: bool, tryAddCharacter: bool) -> bool = "HasCharacter";
            inst fn HasCharacter_Internal(character: u32, fontStyle: crate::UnityEngine::TextCore::Text::FontStyles, fontWeight: crate::UnityEngine::TextCore::Text::TextFontWeight, searchFallbacks: bool, tryAddCharacter: bool) -> bool;
            inst fn HasCharacter_i32_0(character: i32) -> bool = "HasCharacter";
            inst fn HasCharacter_u32__cordl_bool__cordl_bool2(character: u32, searchFallbacks: bool, tryAddCharacter: bool) -> bool = "HasCharacter";
            inst fn HasCharacters_ByRefMut0(text: __il::Gc<__il::Il2CppString>, missingCharacters: __il::ByRefMut<__il::Gc<crate::System::Collections::Generic::List_1<__il::Il2CppChar>>>) -> bool = "HasCharacters";
            inst fn HasCharacters_ByRefMut__cordl_bool__cordl_bool1(text: __il::Gc<__il::Il2CppString>, missingCharacters: __il::ByRefMut<__il::Gc<__il::Il2CppArray<u32>>>, searchFallbacks: bool, tryAddCharacter: bool) -> bool = "HasCharacters";
            inst fn HasCharacters_Il2CppString2(text: __il::Gc<__il::Il2CppString>) -> bool = "HasCharacters";
            inst fn HasRecursion(fontAsset: __il::Gc<crate::UnityEngine::TextCore::Text::FontAsset>) -> bool;
            inst fn HasRecursionInternal(fontAsset: __il::Gc<crate::UnityEngine::TextCore::Text::FontAsset>) -> bool;
            inst fn ImportFontFeatures();
            inst fn InitializeCharacterLookupDictionary();
            inst fn InitializeDictionaryLookupTables();
            inst fn InitializeGlyphLookupDictionary();
            inst fn InitializeGlyphPairAdjustmentRecordsLookupDictionary();
            inst fn InitializeLigatureSubstitutionLookupDictionary();
            static fn InitializeList<T>(source: __il::Gc<crate::System::Collections::ICollection>, list: __il::ByRefMut<__il::Gc<crate::System::Collections::Generic::List_1<T>>>, defaultCapacity: i32);
            static fn InitializeLookup<T>(source: __il::Gc<crate::System::Collections::ICollection>, lookup: __il::ByRefMut<__il::Gc<crate::System::Collections::Generic::Dictionary_2<u32, T>>>, defaultCapacity: i32);
            inst fn InitializeMarkToBaseAdjustmentRecordsLookupDictionary();
            inst fn InitializeMarkToMarkAdjustmentRecordsLookupDictionary();
            inst fn IsBitmap() -> bool;
            inst fn IsColor() -> bool;
            inst fn IsRaster() -> bool;
            inst fn LoadFontFace() -> crate::UnityEngine::TextCore::LowLevel::FontEngineError;
            ctor fn New();
            virtual(4) fn OnDestroy();
            inst fn ReadFontAssetDefinition();
            static fn RegisterAtlasTextureForApply(texture: __il::Gc<crate::UnityEngine::Texture2D>);
            inst fn RegisterCallbackInstance(instance: __il::Gc<crate::UnityEngine::TextCore::Text::FontAsset>);
            static fn RegisterFontAssetForFontFeatureUpdate(fontAsset: __il::Gc<crate::UnityEngine::TextCore::Text::FontAsset>);
            static fn RegisterFontAssetForKerningUpdate(fontAsset: __il::Gc<crate::UnityEngine::TextCore::Text::FontAsset>);
            inst fn RemoveCharacterInLookupCache(unicode: u32, fontStyle: crate::UnityEngine::TextCore::Text::FontStyles, fontWeight: crate::UnityEngine::TextCore::Text::TextFontWeight);
            inst fn SetupNewAtlasTexture();
            inst fn SortAllTables();
            inst fn SortCharacterTable();
            inst fn SortFontFeatureTable();
            inst fn SortGlyphTable();
            inst fn TryAddCharacterInternal_ByRefMut0(unicode: u32, character: __il::ByRefMut<__il::Gc<crate::UnityEngine::TextCore::Text::Character>>) -> bool = "TryAddCharacterInternal";
            inst fn TryAddCharacterInternal_FontStyles_TextFontWeight_ByRefMut__cordl_bool1(unicode: u32, fontStyle: crate::UnityEngine::TextCore::Text::FontStyles, fontWeight: crate::UnityEngine::TextCore::Text::TextFontWeight, character: __il::ByRefMut<__il::Gc<crate::UnityEngine::TextCore::Text::Character>>, populateLigatures: bool) -> bool = "TryAddCharacterInternal";
            inst fn TryAddCharacters_Il2CppArray_ByRefMut__cordl_bool1(unicodes: __il::Gc<__il::Il2CppArray<u32>>, missingUnicodes: __il::ByRefMut<__il::Gc<__il::Il2CppArray<u32>>>, includeFontFeatures: bool) -> bool = "TryAddCharacters";
            inst fn TryAddCharacters_Il2CppArray__cordl_bool0(unicodes: __il::Gc<__il::Il2CppArray<u32>>, includeFontFeatures: bool) -> bool = "TryAddCharacters";
            inst fn TryAddCharacters_Il2CppString_ByRefMut__cordl_bool3(characters: __il::Gc<__il::Il2CppString>, missingCharacters: __il::ByRefMut<__il::Gc<__il::Il2CppString>>, includeFontFeatures: bool) -> bool = "TryAddCharacters";
            inst fn TryAddCharacters_Il2CppString__cordl_bool2(characters: __il::Gc<__il::Il2CppString>, includeFontFeatures: bool) -> bool = "TryAddCharacters";
            inst fn TryAddGlyphInternal(glyphIndex: u32, glyph: __il::ByRefMut<__il::Gc<crate::UnityEngine::TextCore::Glyph>>, populateLigatures: bool) -> bool;
            inst fn TryAddGlyphToAtlas(glyphIndex: u32, glyph: __il::ByRefMut<__il::Gc<crate::UnityEngine::TextCore::Glyph>>, populateLigatures: bool) -> bool;
            inst fn TryAddGlyphToTexture(glyphIndex: u32, glyph: __il::ByRefMut<__il::Gc<crate::UnityEngine::TextCore::Glyph>>, populateLigatures: bool) -> bool;
            inst fn TryAddGlyphVariantIndexInternal(unicode: u32, nextCharacter: u32, variantGlyphIndex: u32) -> bool;
            inst fn TryAddGlyphs(glyphsToAdd: __il::Gc<crate::System::Collections::Generic::List_1<u32>>) -> bool;
            inst fn TryAddGlyphsToNewAtlasTexture() -> bool;
            inst fn TryGetGlyphVariantIndexInternal(unicode: u32, nextCharacter: u32, variantGlyphIndex: __il::ByRefMut<u32>) -> bool;
            static fn UpdateAtlasTexturesInQueue();
            inst fn UpdateBoldSpacing_0() = "UpdateBoldSpacing";
            static fn UpdateBoldSpacing_IntPtr_i32_1(ptr: crate::System::IntPtr, boldSpacing: i32) = "UpdateBoldSpacing";
            inst fn UpdateBoldWeight_0() = "UpdateBoldWeight";
            static fn UpdateBoldWeight_IntPtr_f32_1(ptr: crate::System::IntPtr, boldWeight: f32) = "UpdateBoldWeight";
            inst fn UpdateDiacriticalMarkAdjustmentRecords();
            inst fn UpdateFaceInfo_0() = "UpdateFaceInfo";
            static fn UpdateFaceInfo_Injected(ptr: crate::System::IntPtr, faceInfo: __il::ByRef<crate::UnityEngine::TextCore::FaceInfo>);
            static fn UpdateFaceInfo_IntPtr_FaceInfo1(ptr: crate::System::IntPtr, faceInfo: crate::UnityEngine::TextCore::FaceInfo) = "UpdateFaceInfo";
            inst fn UpdateFallbacks_0() = "UpdateFallbacks";
            static fn UpdateFallbacks_Injected(ptr: crate::System::IntPtr, fallbacks: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>);
            static fn UpdateFallbacks_IntPtr_Il2CppArray1(ptr: crate::System::IntPtr, fallbacks: __il::Gc<__il::Il2CppArray<crate::System::IntPtr>>) = "UpdateFallbacks";
            inst fn UpdateFontAssetData();
            static fn UpdateFontAssetsInUpdateQueue();
            static fn UpdateFontFeaturesForFontAssetsInQueue();
            inst fn UpdateFontFeaturesForNewlyAddedGlyphs();
            inst fn UpdateGPOSFontFeaturesForNewlyAddedGlyphs();
            inst fn UpdateGSUBFontFeaturesForNewGlyphIndex(glyphIndex: u32);
            inst fn UpdateGlyphAdjustmentRecords();
            inst fn UpdateGlyphAdjustmentRecordsForNewGlyphs();
            inst fn UpdateItalicAngle_0() = "UpdateItalicAngle";
            static fn UpdateItalicAngle_IntPtr_u8_1(ptr: crate::System::IntPtr, italicAngle: u8) = "UpdateItalicAngle";
            inst fn UpdateLigatureSubstitutionRecords();
            inst fn UpdateRenderMode_0() = "UpdateRenderMode";
            static fn UpdateRenderMode_IntPtr_GlyphRenderMode1(ptr: crate::System::IntPtr, renderMode: crate::UnityEngine::TextCore::LowLevel::GlyphRenderMode) = "UpdateRenderMode";
            inst fn UpdateWeightFallbacks_0() = "UpdateWeightFallbacks";
            static fn UpdateWeightFallbacks_Injected(ptr: crate::System::IntPtr, regularFallbacks: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, italicFallbacks: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>);
            static fn UpdateWeightFallbacks_IntPtr_Il2CppArray_Il2CppArray1(ptr: crate::System::IntPtr, regularFallbacks: __il::Gc<__il::Il2CppArray<crate::System::IntPtr>>, italicFallbacks: __il::Gc<__il::Il2CppArray<crate::System::IntPtr>>) = "UpdateWeightFallbacks";
            inst fn _TryAddGlyphs_b__231_0(glyphId: u32) -> bool = "<TryAddGlyphs>b__231_0";
            inst fn _ctor() = ".ctor";
            inst fn get_atlasHeight() -> i32;
            inst fn get_atlasPadding() -> i32;
            inst fn get_atlasPopulationMode() -> crate::UnityEngine::TextCore::Text::AtlasPopulationMode;
            inst fn get_atlasRenderMode() -> crate::UnityEngine::TextCore::LowLevel::GlyphRenderMode;
            inst fn get_atlasTexture() -> __il::Gc<crate::UnityEngine::Texture2D>;
            inst fn get_atlasTextureCount() -> i32;
            inst fn get_atlasTextures() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Texture2D>>>;
            inst fn get_atlasWidth() -> i32;
            inst fn get_boldStyleSpacing() -> f32;
            inst fn get_boldStyleWeight() -> f32;
            inst fn get_characterLookupTable() -> __il::Gc<crate::System::Collections::Generic::Dictionary_2<u32, __il::Gc<crate::UnityEngine::TextCore::Text::Character>>>;
            inst fn get_characterTable() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::TextCore::Text::Character>>>;
            inst fn get_clearDynamicDataOnBuild() -> bool;
            inst fn get_faceInfo() -> crate::UnityEngine::TextCore::FaceInfo;
            inst fn get_fallbackFontAssetTable() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::TextCore::Text::FontAsset>>>;
            inst fn get_familyNameHashCode() -> i32;
            inst fn get_fontAssetCreationEditorSettings() -> crate::UnityEngine::TextCore::Text::FontAssetCreationEditorSettings;
            inst fn get_fontFeatureTable() -> __il::Gc<crate::UnityEngine::TextCore::Text::FontFeatureTable>;
            inst fn get_fontWeightTable() -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::TextCore::Text::FontWeightPair>>;
            inst fn get_freeGlyphRects() -> __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::TextCore::GlyphRect>>;
            inst fn get_getFontFeatures() -> bool;
            inst fn get_glyphLookupTable() -> __il::Gc<crate::System::Collections::Generic::Dictionary_2<u32, __il::Gc<crate::UnityEngine::TextCore::Glyph>>>;
            inst fn get_glyphTable() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::TextCore::Glyph>>>;
            inst fn get_isMultiAtlasTexturesEnabled() -> bool;
            inst fn get_italicStyleSlant() -> u8;
            inst fn get_nativeFontAsset() -> crate::System::IntPtr;
            inst fn get_regularStyleSpacing() -> f32;
            inst fn get_regularStyleWeight() -> f32;
            inst fn get_sourceFontFile() -> __il::Gc<crate::UnityEngine::Font>;
            inst fn get_styleNameHashCode() -> i32;
            inst fn get_tabMultiple() -> u8;
            inst fn get_usedGlyphRects() -> __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::TextCore::GlyphRect>>;
            inst fn set_atlasHeight(value: i32);
            inst fn set_atlasPadding(value: i32);
            inst fn set_atlasPopulationMode(value: crate::UnityEngine::TextCore::Text::AtlasPopulationMode);
            inst fn set_atlasRenderMode(value: crate::UnityEngine::TextCore::LowLevel::GlyphRenderMode);
            inst fn set_atlasTextures(value: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Texture2D>>>);
            inst fn set_atlasWidth(value: i32);
            inst fn set_boldStyleSpacing(value: f32);
            inst fn set_boldStyleWeight(value: f32);
            inst fn set_characterTable(value: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::TextCore::Text::Character>>>);
            inst fn set_clearDynamicDataOnBuild(value: bool);
            inst fn set_faceInfo(value: crate::UnityEngine::TextCore::FaceInfo);
            inst fn set_fallbackFontAssetTable(value: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::TextCore::Text::FontAsset>>>);
            inst fn set_familyNameHashCode(value: i32);
            inst fn set_fontAssetCreationEditorSettings(value: crate::UnityEngine::TextCore::Text::FontAssetCreationEditorSettings);
            inst fn set_fontFeatureTable(value: __il::Gc<crate::UnityEngine::TextCore::Text::FontFeatureTable>);
            inst fn set_fontWeightTable(value: __il::Gc<__il::Il2CppArray<crate::UnityEngine::TextCore::Text::FontWeightPair>>);
            inst fn set_freeGlyphRects(value: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::TextCore::GlyphRect>>);
            inst fn set_getFontFeatures(value: bool);
            inst fn set_glyphTable(value: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::TextCore::Glyph>>>);
            inst fn set_isMultiAtlasTexturesEnabled(value: bool);
            inst fn set_italicStyleSlant(value: u8);
            inst fn set_regularStyleSpacing(value: f32);
            inst fn set_regularStyleWeight(value: f32);
            inst fn set_sourceFontFile(value: __il::Gc<crate::UnityEngine::Font>);
            inst fn set_styleNameHashCode(value: i32);
            inst fn set_tabMultiple(value: u8);
            inst fn set_usedGlyphRects(value: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::TextCore::GlyphRect>>);
        }
    }
}
