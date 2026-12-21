use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+TextCore+LowLevel+FontEngine")]
cordl_type! {
    #[il2cpp("UnityEngine.TextCore.LowLevel", "FontEngine", feature = "UnityEngine+TextCore+LowLevel+FontEngine")]
    class FontEngine: __il::Il2CppObject {
        methods {
            static fn GenericListToMarshallingArray<T>(srcList: __il::ByRefMut<__il::Gc<crate::System::Collections::Generic::List_1<T>>>, dstArray: __il::ByRefMut<__il::Gc<__il::Il2CppArray<T>>>);
            static fn GetAllLigatureSubstitutionRecords() -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::TextCore::LowLevel::LigatureSubstitutionRecord>>;
            static fn GetAllMarkToBaseAdjustmentRecords() -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::TextCore::LowLevel::MarkToBaseAdjustmentRecord>>;
            static fn GetAllMarkToBaseAdjustmentRecords_Injected(ret: __il::ByRefMut<crate::UnityEngine::Bindings::BlittableArrayWrapper>);
            static fn GetAllMarkToMarkAdjustmentRecords() -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::TextCore::LowLevel::MarkToMarkAdjustmentRecord>>;
            static fn GetAllMarkToMarkAdjustmentRecords_Injected(ret: __il::ByRefMut<crate::UnityEngine::Bindings::BlittableArrayWrapper>);
            static fn GetAllPairAdjustmentRecords() -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::TextCore::LowLevel::GlyphPairAdjustmentRecord>>;
            static fn GetAllPairAdjustmentRecords_Injected(ret: __il::ByRefMut<crate::UnityEngine::Bindings::BlittableArrayWrapper>);
            static fn GetFaceInfo() -> crate::UnityEngine::TextCore::FaceInfo;
            static fn GetFaceInfo_Internal(faceInfo: __il::ByRefMut<crate::UnityEngine::TextCore::FaceInfo>) -> i32;
            static fn GetFontFaces() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            static fn GetFontFaces_Internal() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            static fn GetGlyphIndex(unicode: u32) -> u32;
            static fn GetGlyphPairAdjustmentTable(glyphIndexes: __il::Gc<__il::Il2CppArray<u32>>) -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::TextCore::LowLevel::GlyphPairAdjustmentRecord>>;
            static fn GetLigatureSubstitutionRecordsFromMarshallingArray(ligatureSubstitutionRecords: __il::Gc<__il::Il2CppArray<crate::UnityEngine::TextCore::LowLevel::LigatureSubstitutionRecord>>) -> i32;
            static fn GetLigatureSubstitutionRecords_Il2CppArray2(glyphIndexes: __il::Gc<__il::Il2CppArray<u32>>) -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::TextCore::LowLevel::LigatureSubstitutionRecord>> = "GetLigatureSubstitutionRecords";
            static fn GetLigatureSubstitutionRecords_List_1_1(glyphIndexes: __il::Gc<crate::System::Collections::Generic::List_1<u32>>) -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::TextCore::LowLevel::LigatureSubstitutionRecord>> = "GetLigatureSubstitutionRecords";
            static fn GetLigatureSubstitutionRecords_u32_0(glyphIndex: u32) -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::TextCore::LowLevel::LigatureSubstitutionRecord>> = "GetLigatureSubstitutionRecords";
            static fn GetMarkToBaseAdjustmentRecordsFromMarshallingArray(adjustmentRecords: crate::System::Span_1<crate::UnityEngine::TextCore::LowLevel::MarkToBaseAdjustmentRecord>) -> i32;
            static fn GetMarkToBaseAdjustmentRecordsFromMarshallingArray_Injected(adjustmentRecords: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>) -> i32;
            static fn GetMarkToBaseAdjustmentRecords_Il2CppArray1(glyphIndexes: __il::Gc<__il::Il2CppArray<u32>>) -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::TextCore::LowLevel::MarkToBaseAdjustmentRecord>> = "GetMarkToBaseAdjustmentRecords";
            static fn GetMarkToBaseAdjustmentRecords_List_1_0(glyphIndexes: __il::Gc<crate::System::Collections::Generic::List_1<u32>>) -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::TextCore::LowLevel::MarkToBaseAdjustmentRecord>> = "GetMarkToBaseAdjustmentRecords";
            static fn GetMarkToMarkAdjustmentRecordsFromMarshallingArray(adjustmentRecords: crate::System::Span_1<crate::UnityEngine::TextCore::LowLevel::MarkToMarkAdjustmentRecord>) -> i32;
            static fn GetMarkToMarkAdjustmentRecordsFromMarshallingArray_Injected(adjustmentRecords: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>) -> i32;
            static fn GetMarkToMarkAdjustmentRecords_Il2CppArray1(glyphIndexes: __il::Gc<__il::Il2CppArray<u32>>) -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::TextCore::LowLevel::MarkToMarkAdjustmentRecord>> = "GetMarkToMarkAdjustmentRecords";
            static fn GetMarkToMarkAdjustmentRecords_List_1_0(glyphIndexes: __il::Gc<crate::System::Collections::Generic::List_1<u32>>) -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::TextCore::LowLevel::MarkToMarkAdjustmentRecord>> = "GetMarkToMarkAdjustmentRecords";
            static fn GetPairAdjustmentRecordsFromMarshallingArray(glyphPairAdjustmentRecords: crate::System::Span_1<crate::UnityEngine::TextCore::LowLevel::GlyphPairAdjustmentRecord>) -> i32;
            static fn GetPairAdjustmentRecordsFromMarshallingArray_Injected(glyphPairAdjustmentRecords: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>) -> i32;
            static fn GetPairAdjustmentRecords_Il2CppArray1(glyphIndexes: __il::Gc<__il::Il2CppArray<u32>>) -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::TextCore::LowLevel::GlyphPairAdjustmentRecord>> = "GetPairAdjustmentRecords";
            static fn GetPairAdjustmentRecords_List_1_0(glyphIndexes: __il::Gc<crate::System::Collections::Generic::List_1<u32>>) -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::TextCore::LowLevel::GlyphPairAdjustmentRecord>> = "GetPairAdjustmentRecords";
            static fn GetVariantGlyphIndex(unicode: u32, variantSelectorUnicode: u32) -> u32;
            static fn GlyphIndexToMarshallingArray(glyphIndex: u32, dstArray: __il::ByRefMut<__il::Gc<__il::Il2CppArray<u32>>>);
            static fn IsColorFontFace() -> bool;
            static fn LoadFontFace_Font_f32_i32_2(font: __il::Gc<crate::UnityEngine::Font>, pointSize: f32, faceIndex: i32) -> crate::UnityEngine::TextCore::LowLevel::FontEngineError = "LoadFontFace";
            static fn LoadFontFace_Il2CppString0(filePath: __il::Gc<__il::Il2CppString>) -> crate::UnityEngine::TextCore::LowLevel::FontEngineError = "LoadFontFace";
            static fn LoadFontFace_Il2CppString_Il2CppString_f32_3(familyName: __il::Gc<__il::Il2CppString>, styleName: __il::Gc<__il::Il2CppString>, pointSize: f32) -> crate::UnityEngine::TextCore::LowLevel::FontEngineError = "LoadFontFace";
            static fn LoadFontFace_Il2CppString_f32_i32_1(filePath: __il::Gc<__il::Il2CppString>, pointSize: f32, faceIndex: i32) -> crate::UnityEngine::TextCore::LowLevel::FontEngineError = "LoadFontFace";
            static fn LoadFontFace_Internal(filePath: __il::Gc<__il::Il2CppString>) -> i32;
            static fn LoadFontFace_Internal_Injected(filePath: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>) -> i32;
            static fn LoadFontFace_With_Size_And_FaceIndex_Internal(filePath: __il::Gc<__il::Il2CppString>, pointSize: i32, faceIndex: i32) -> i32;
            static fn LoadFontFace_With_Size_And_FaceIndex_Internal_Injected(filePath: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, pointSize: i32, faceIndex: i32) -> i32;
            static fn LoadFontFace_With_Size_and_FaceIndex_FromFont_Internal(font: __il::Gc<crate::UnityEngine::Font>, pointSize: i32, faceIndex: i32) -> i32;
            static fn LoadFontFace_With_Size_and_FaceIndex_FromFont_Internal_Injected(font: crate::System::IntPtr, pointSize: i32, faceIndex: i32) -> i32;
            static fn LoadFontFace_With_Size_by_FamilyName_and_StyleName_Internal(familyName: __il::Gc<__il::Il2CppString>, styleName: __il::Gc<__il::Il2CppString>, pointSize: i32) -> i32;
            static fn LoadFontFace_With_Size_by_FamilyName_and_StyleName_Internal_Injected(familyName: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, styleName: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, pointSize: i32) -> i32;
            static fn PopulateLigatureSubstitutionRecordMarshallingArray(glyphIndexes: __il::Gc<__il::Il2CppArray<u32>>, recordCount: __il::ByRefMut<i32>) -> i32;
            static fn PopulateLigatureSubstitutionRecordMarshallingArray_Injected(glyphIndexes: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, recordCount: __il::ByRefMut<i32>) -> i32;
            static fn PopulateMarkToBaseAdjustmentRecordMarshallingArray(glyphIndexes: __il::Gc<__il::Il2CppArray<u32>>, recordCount: __il::ByRefMut<i32>) -> i32;
            static fn PopulateMarkToBaseAdjustmentRecordMarshallingArray_Injected(glyphIndexes: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, recordCount: __il::ByRefMut<i32>) -> i32;
            static fn PopulateMarkToMarkAdjustmentRecordMarshallingArray(glyphIndexes: __il::Gc<__il::Il2CppArray<u32>>, recordCount: __il::ByRefMut<i32>) -> i32;
            static fn PopulateMarkToMarkAdjustmentRecordMarshallingArray_Injected(glyphIndexes: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, recordCount: __il::ByRefMut<i32>) -> i32;
            static fn PopulatePairAdjustmentRecordMarshallingArray(glyphIndexes: __il::Gc<__il::Il2CppArray<u32>>, recordCount: __il::ByRefMut<i32>) -> i32;
            static fn PopulatePairAdjustmentRecordMarshallingArray_Injected(glyphIndexes: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, recordCount: __il::ByRefMut<i32>) -> i32;
            static fn PopulatePairAdjustmentRecordMarshallingArray_from_KernTable(glyphIndexes: __il::Gc<__il::Il2CppArray<u32>>, recordCount: __il::ByRefMut<i32>) -> i32;
            static fn PopulatePairAdjustmentRecordMarshallingArray_from_KernTable_Injected(glyphIndexes: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, recordCount: __il::ByRefMut<i32>) -> i32;
            static fn ResetAtlasTexture(texture: __il::Gc<crate::UnityEngine::Texture2D>);
            static fn ResetAtlasTexture_Injected(texture: crate::System::IntPtr);
            static fn SetMarshallingArraySize<T>(marshallingArray: __il::ByRefMut<__il::Gc<__il::Il2CppArray<T>>>, recordCount: i32);
            static fn SetTextureUploadMode(shouldUploadImmediately: bool);
            static fn TryAddGlyphToTexture(glyphIndex: u32, padding: i32, packingMode: crate::UnityEngine::TextCore::LowLevel::GlyphPackingMode, freeGlyphRects: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::TextCore::GlyphRect>>, usedGlyphRects: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::TextCore::GlyphRect>>, renderMode: crate::UnityEngine::TextCore::LowLevel::GlyphRenderMode, texture: __il::Gc<crate::UnityEngine::Texture2D>, glyph: __il::ByRefMut<__il::Gc<crate::UnityEngine::TextCore::Glyph>>) -> bool;
            static fn TryAddGlyphToTexture_Internal(glyphIndex: u32, padding: i32, packingMode: crate::UnityEngine::TextCore::LowLevel::GlyphPackingMode, freeGlyphRects: __il::Gc<__il::Il2CppArray<crate::UnityEngine::TextCore::GlyphRect>>, freeGlyphRectCount: __il::ByRefMut<i32>, usedGlyphRects: __il::Gc<__il::Il2CppArray<crate::UnityEngine::TextCore::GlyphRect>>, usedGlyphRectCount: __il::ByRefMut<i32>, renderMode: crate::UnityEngine::TextCore::LowLevel::GlyphRenderMode, texture: __il::Gc<crate::UnityEngine::Texture2D>, glyph: __il::ByRefMut<crate::UnityEngine::TextCore::LowLevel::GlyphMarshallingStruct>) -> bool;
            static fn TryAddGlyphToTexture_Internal_Injected(glyphIndex: u32, padding: i32, packingMode: crate::UnityEngine::TextCore::LowLevel::GlyphPackingMode, freeGlyphRects: __il::ByRefMut<crate::UnityEngine::Bindings::BlittableArrayWrapper>, freeGlyphRectCount: __il::ByRefMut<i32>, usedGlyphRects: __il::ByRefMut<crate::UnityEngine::Bindings::BlittableArrayWrapper>, usedGlyphRectCount: __il::ByRefMut<i32>, renderMode: crate::UnityEngine::TextCore::LowLevel::GlyphRenderMode, texture: crate::System::IntPtr, glyph: __il::ByRefMut<crate::UnityEngine::TextCore::LowLevel::GlyphMarshallingStruct>) -> bool;
            static fn TryAddGlyphsToTexture(glyphIndexes: __il::Gc<crate::System::Collections::Generic::List_1<u32>>, padding: i32, packingMode: crate::UnityEngine::TextCore::LowLevel::GlyphPackingMode, freeGlyphRects: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::TextCore::GlyphRect>>, usedGlyphRects: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::TextCore::GlyphRect>>, renderMode: crate::UnityEngine::TextCore::LowLevel::GlyphRenderMode, texture: __il::Gc<crate::UnityEngine::Texture2D>, glyphs: __il::ByRefMut<__il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::TextCore::Glyph>>>>) -> bool;
            static fn TryAddGlyphsToTexture_Internal(glyphIndex: __il::Gc<__il::Il2CppArray<u32>>, padding: i32, packingMode: crate::UnityEngine::TextCore::LowLevel::GlyphPackingMode, freeGlyphRects: __il::Gc<__il::Il2CppArray<crate::UnityEngine::TextCore::GlyphRect>>, freeGlyphRectCount: __il::ByRefMut<i32>, usedGlyphRects: __il::Gc<__il::Il2CppArray<crate::UnityEngine::TextCore::GlyphRect>>, usedGlyphRectCount: __il::ByRefMut<i32>, renderMode: crate::UnityEngine::TextCore::LowLevel::GlyphRenderMode, texture: __il::Gc<crate::UnityEngine::Texture2D>, glyphs: __il::Gc<__il::Il2CppArray<crate::UnityEngine::TextCore::LowLevel::GlyphMarshallingStruct>>, glyphCount: __il::ByRefMut<i32>) -> bool;
            static fn TryAddGlyphsToTexture_Internal_Injected(glyphIndex: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, padding: i32, packingMode: crate::UnityEngine::TextCore::LowLevel::GlyphPackingMode, freeGlyphRects: __il::ByRefMut<crate::UnityEngine::Bindings::BlittableArrayWrapper>, freeGlyphRectCount: __il::ByRefMut<i32>, usedGlyphRects: __il::ByRefMut<crate::UnityEngine::Bindings::BlittableArrayWrapper>, usedGlyphRectCount: __il::ByRefMut<i32>, renderMode: crate::UnityEngine::TextCore::LowLevel::GlyphRenderMode, texture: crate::System::IntPtr, glyphs: __il::ByRefMut<crate::UnityEngine::Bindings::BlittableArrayWrapper>, glyphCount: __il::ByRefMut<i32>) -> bool;
            static fn TryGetGlyphWithIndexValue(glyphIndex: u32, flags: crate::UnityEngine::TextCore::LowLevel::GlyphLoadFlags, glyph: __il::ByRefMut<__il::Gc<crate::UnityEngine::TextCore::Glyph>>) -> bool;
            static fn TryGetGlyphWithIndexValue_Internal(glyphIndex: u32, loadFlags: crate::UnityEngine::TextCore::LowLevel::GlyphLoadFlags, glyphStruct: __il::ByRefMut<crate::UnityEngine::TextCore::LowLevel::GlyphMarshallingStruct>) -> bool;
            static fn TryGetGlyphWithUnicodeValue(unicode: u32, flags: crate::UnityEngine::TextCore::LowLevel::GlyphLoadFlags, glyph: __il::ByRefMut<__il::Gc<crate::UnityEngine::TextCore::Glyph>>) -> bool;
            static fn TryGetGlyphWithUnicodeValue_Internal(unicode: u32, loadFlags: crate::UnityEngine::TextCore::LowLevel::GlyphLoadFlags, glyphStruct: __il::ByRefMut<crate::UnityEngine::TextCore::LowLevel::GlyphMarshallingStruct>) -> bool;
            static fn TryGetSystemFontReference(familyName: __il::Gc<__il::Il2CppString>, styleName: __il::Gc<__il::Il2CppString>, fontRef: __il::ByRefMut<crate::UnityEngine::TextCore::LowLevel::FontReference>) -> bool;
            static fn TryGetSystemFontReference_Internal(familyName: __il::Gc<__il::Il2CppString>, styleName: __il::Gc<__il::Il2CppString>, fontRef: __il::ByRefMut<crate::UnityEngine::TextCore::LowLevel::FontReference>) -> bool;
            static fn TryGetSystemFontReference_Internal_Injected(familyName: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, styleName: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, fontRef: __il::ByRefMut<crate::UnityEngine::TextCore::LowLevel::FontReference>) -> bool;
            static fn UnloadFontFace() -> crate::UnityEngine::TextCore::LowLevel::FontEngineError;
            static fn UnloadFontFace_Internal() -> i32;
        }
    }
}
