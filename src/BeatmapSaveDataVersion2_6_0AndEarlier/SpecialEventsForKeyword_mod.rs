use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapSaveDataVersion2_6_0AndEarlier+SpecialEventsForKeyword")]
cordl_type! {
    #[il2cpp("BeatmapSaveDataVersion2_6_0AndEarlier", "SpecialEventsForKeyword", feature = "BeatmapSaveDataVersion2_6_0AndEarlier+SpecialEventsForKeyword")]
    class SpecialEventsForKeyword: __il::Il2CppObject {
        fields {
            pub _keyword: __il::Gc<__il::Il2CppString>,
            pub _specialEvents: __il::Gc<crate::System::Collections::Generic::List_1<crate::BeatmapSaveDataCommon::BeatmapEventType>>,
        }
        methods {
            ctor fn New(keyword: __il::Gc<__il::Il2CppString>, specialEvents: __il::Gc<crate::System::Collections::Generic::List_1<crate::BeatmapSaveDataCommon::BeatmapEventType>>);
            inst fn _ctor(keyword: __il::Gc<__il::Il2CppString>, specialEvents: __il::Gc<crate::System::Collections::Generic::List_1<crate::BeatmapSaveDataCommon::BeatmapEventType>>) = ".ctor";
            inst fn get_keyword() -> __il::Gc<__il::Il2CppString>;
            inst fn get_specialEvents() -> __il::Gc<crate::System::Collections::Generic::List_1<crate::BeatmapSaveDataCommon::BeatmapEventType>>;
        }
    }
}
