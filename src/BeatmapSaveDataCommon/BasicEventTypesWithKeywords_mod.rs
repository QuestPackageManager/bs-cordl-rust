use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapSaveDataCommon+BasicEventTypesWithKeywords")]
cordl_type! {
    #[il2cpp("BeatmapSaveDataCommon", "BasicEventTypesWithKeywords", feature = "BeatmapSaveDataCommon+BasicEventTypesWithKeywords")]
    class BasicEventTypesWithKeywords: __il::Il2CppObject {
        fields {
            pub d: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::BeatmapSaveDataCommon::BasicEventTypesWithKeywords_BasicEventTypesForKeyword>>>,
        }
        types {
            #[cfg(feature = "BeatmapSaveDataCommon+BasicEventTypesWithKeywords+BasicEventTypesForKeyword")]
            pub BasicEventTypesForKeyword = crate::BeatmapSaveDataCommon::BasicEventTypesWithKeywords_BasicEventTypesForKeyword;
        }
        methods {
            ctor fn New(data: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::BeatmapSaveDataCommon::BasicEventTypesWithKeywords_BasicEventTypesForKeyword>>>);
            inst fn _ctor(data: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::BeatmapSaveDataCommon::BasicEventTypesWithKeywords_BasicEventTypesForKeyword>>>) = ".ctor";
            inst fn get_data() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::BeatmapSaveDataCommon::BasicEventTypesWithKeywords_BasicEventTypesForKeyword>>>;
        }
    }
}
#[cfg(
    feature = "cordl_class_BeatmapSaveDataCommon+BasicEventTypesWithKeywords+BasicEventTypesForKeyword"
)]
cordl_type! {
    #[il2cpp("BeatmapSaveDataCommon", "BasicEventTypesWithKeywords/BasicEventTypesForKeyword", feature = "BeatmapSaveDataCommon+BasicEventTypesWithKeywords+BasicEventTypesForKeyword")]
    class BasicEventTypesWithKeywords_BasicEventTypesForKeyword: __il::Il2CppObject {
        fields {
            pub k: __il::Gc<__il::Il2CppString>,
            pub e: __il::Gc<crate::System::Collections::Generic::List_1<crate::BeatmapSaveDataCommon::BeatmapEventType>>,
        }
        methods {
            ctor fn New(keyword: __il::Gc<__il::Il2CppString>, eventTypes: __il::Gc<crate::System::Collections::Generic::List_1<crate::BeatmapSaveDataCommon::BeatmapEventType>>);
            inst fn _ctor(keyword: __il::Gc<__il::Il2CppString>, eventTypes: __il::Gc<crate::System::Collections::Generic::List_1<crate::BeatmapSaveDataCommon::BeatmapEventType>>) = ".ctor";
            inst fn get_eventTypes() -> __il::Gc<crate::System::Collections::Generic::List_1<crate::BeatmapSaveDataCommon::BeatmapEventType>>;
            inst fn get_keyword() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
