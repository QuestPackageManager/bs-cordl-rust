use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapSaveDataVersion2_6_0AndEarlier+SpecialEventKeywordFiltersData")]
cordl_type! {
    #[il2cpp("BeatmapSaveDataVersion2_6_0AndEarlier", "SpecialEventKeywordFiltersData", feature = "BeatmapSaveDataVersion2_6_0AndEarlier+SpecialEventKeywordFiltersData")]
    class SpecialEventKeywordFiltersData: __il::Il2CppObject {
        fields {
            pub _keywords: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::BeatmapSaveDataVersion2_6_0AndEarlier::SpecialEventsForKeyword>>>,
        }
        methods {
            ctor fn New(keywords: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::BeatmapSaveDataVersion2_6_0AndEarlier::SpecialEventsForKeyword>>>);
            inst fn _ctor(keywords: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::BeatmapSaveDataVersion2_6_0AndEarlier::SpecialEventsForKeyword>>>) = ".ctor";
            inst fn get_keywords() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::BeatmapSaveDataVersion2_6_0AndEarlier::SpecialEventsForKeyword>>>;
        }
    }
}
