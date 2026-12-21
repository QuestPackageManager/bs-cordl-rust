use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TMPro+TMP_FontFeatureTable")]
cordl_type! {
    #[il2cpp("TMPro", "TMP_FontFeatureTable", feature = "TMPro+TMP_FontFeatureTable")]
    class TMP_FontFeatureTable: __il::Il2CppObject {
        fields {
            pub m_MultipleSubstitutionRecords: __il::Gc<crate::System::Collections::Generic::List_1<crate::TMPro::MultipleSubstitutionRecord>>,
            pub m_LigatureSubstitutionRecords: __il::Gc<crate::System::Collections::Generic::List_1<crate::TMPro::LigatureSubstitutionRecord>>,
            pub m_GlyphPairAdjustmentRecords: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::TextCore::LowLevel::GlyphPairAdjustmentRecord>>,
            pub m_MarkToBaseAdjustmentRecords: __il::Gc<crate::System::Collections::Generic::List_1<crate::TMPro::MarkToBaseAdjustmentRecord>>,
            pub m_MarkToMarkAdjustmentRecords: __il::Gc<crate::System::Collections::Generic::List_1<crate::TMPro::MarkToMarkAdjustmentRecord>>,
            pub m_LigatureSubstitutionRecordLookup: __il::Gc<crate::System::Collections::Generic::Dictionary_2<u32, __il::Gc<crate::System::Collections::Generic::List_1<crate::TMPro::LigatureSubstitutionRecord>>>>,
            pub m_GlyphPairAdjustmentRecordLookup: __il::Gc<crate::System::Collections::Generic::Dictionary_2<u32, crate::UnityEngine::TextCore::LowLevel::GlyphPairAdjustmentRecord>>,
            pub m_MarkToBaseAdjustmentRecordLookup: __il::Gc<crate::System::Collections::Generic::Dictionary_2<u32, crate::TMPro::MarkToBaseAdjustmentRecord>>,
            pub m_MarkToMarkAdjustmentRecordLookup: __il::Gc<crate::System::Collections::Generic::Dictionary_2<u32, crate::TMPro::MarkToMarkAdjustmentRecord>>,
        }
        methods {
            ctor fn New();
            inst fn SortGlyphPairAdjustmentRecords();
            inst fn SortMarkToBaseAdjustmentRecords();
            inst fn SortMarkToMarkAdjustmentRecords();
            inst fn _ctor() = ".ctor";
            inst fn get_MarkToBaseAdjustmentRecords() -> __il::Gc<crate::System::Collections::Generic::List_1<crate::TMPro::MarkToBaseAdjustmentRecord>>;
            inst fn get_MarkToMarkAdjustmentRecords() -> __il::Gc<crate::System::Collections::Generic::List_1<crate::TMPro::MarkToMarkAdjustmentRecord>>;
            inst fn get_glyphPairAdjustmentRecords() -> __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::TextCore::LowLevel::GlyphPairAdjustmentRecord>>;
            inst fn get_ligatureRecords() -> __il::Gc<crate::System::Collections::Generic::List_1<crate::TMPro::LigatureSubstitutionRecord>>;
            inst fn get_multipleSubstitutionRecords() -> __il::Gc<crate::System::Collections::Generic::List_1<crate::TMPro::MultipleSubstitutionRecord>>;
            inst fn set_MarkToBaseAdjustmentRecords(value: __il::Gc<crate::System::Collections::Generic::List_1<crate::TMPro::MarkToBaseAdjustmentRecord>>);
            inst fn set_MarkToMarkAdjustmentRecords(value: __il::Gc<crate::System::Collections::Generic::List_1<crate::TMPro::MarkToMarkAdjustmentRecord>>);
            inst fn set_glyphPairAdjustmentRecords(value: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::TextCore::LowLevel::GlyphPairAdjustmentRecord>>);
            inst fn set_ligatureRecords(value: __il::Gc<crate::System::Collections::Generic::List_1<crate::TMPro::LigatureSubstitutionRecord>>);
            inst fn set_multipleSubstitutionRecords(value: __il::Gc<crate::System::Collections::Generic::List_1<crate::TMPro::MultipleSubstitutionRecord>>);
        }
    }
}
