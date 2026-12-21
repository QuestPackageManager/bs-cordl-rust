use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+TextCore+Text+FontFeatureTable")]
cordl_type! {
    #[il2cpp("UnityEngine.TextCore.Text", "FontFeatureTable", feature = "UnityEngine+TextCore+Text+FontFeatureTable")]
    class FontFeatureTable: __il::Il2CppObject {
        fields {
            pub m_MultipleSubstitutionRecords: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::TextCore::LowLevel::MultipleSubstitutionRecord>>,
            pub m_LigatureSubstitutionRecords: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::TextCore::LowLevel::LigatureSubstitutionRecord>>,
            pub m_GlyphPairAdjustmentRecords: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::TextCore::LowLevel::GlyphPairAdjustmentRecord>>,
            pub m_MarkToBaseAdjustmentRecords: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::TextCore::LowLevel::MarkToBaseAdjustmentRecord>>,
            pub m_MarkToMarkAdjustmentRecords: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::TextCore::LowLevel::MarkToMarkAdjustmentRecord>>,
            pub m_LigatureSubstitutionRecordLookup: __il::Gc<crate::System::Collections::Generic::Dictionary_2<u32, __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::TextCore::LowLevel::LigatureSubstitutionRecord>>>>,
            pub m_GlyphPairAdjustmentRecordLookup: __il::Gc<crate::System::Collections::Generic::Dictionary_2<u32, crate::UnityEngine::TextCore::LowLevel::GlyphPairAdjustmentRecord>>,
            pub m_MarkToBaseAdjustmentRecordLookup: __il::Gc<crate::System::Collections::Generic::Dictionary_2<u32, crate::UnityEngine::TextCore::LowLevel::MarkToBaseAdjustmentRecord>>,
            pub m_MarkToMarkAdjustmentRecordLookup: __il::Gc<crate::System::Collections::Generic::Dictionary_2<u32, crate::UnityEngine::TextCore::LowLevel::MarkToMarkAdjustmentRecord>>,
        }
        methods {
            ctor fn New();
            inst fn SortGlyphPairAdjustmentRecords();
            inst fn SortMarkToBaseAdjustmentRecords();
            inst fn SortMarkToMarkAdjustmentRecords();
            inst fn _ctor() = ".ctor";
            inst fn get_MarkToBaseAdjustmentRecords() -> __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::TextCore::LowLevel::MarkToBaseAdjustmentRecord>>;
            inst fn get_MarkToMarkAdjustmentRecords() -> __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::TextCore::LowLevel::MarkToMarkAdjustmentRecord>>;
            inst fn get_glyphPairAdjustmentRecords() -> __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::TextCore::LowLevel::GlyphPairAdjustmentRecord>>;
        }
    }
}
