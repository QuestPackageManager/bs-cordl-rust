use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapSaveDataVersion3+FxEventsCollection")]
cordl_type! {
    #[il2cpp("BeatmapSaveDataVersion3", "FxEventsCollection", feature = "BeatmapSaveDataVersion3+FxEventsCollection")]
    class FxEventsCollection: __il::Il2CppObject {
        fields {
            pub _il: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::BeatmapSaveDataVersion3::IntFxEventBaseData>>>,
            pub _fl: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::BeatmapSaveDataVersion3::FloatFxEventBaseData>>>,
        }
        methods {
            inst fn AddEventAndGetIndex_FloatFxEventBaseData0(e: __il::Gc<crate::BeatmapSaveDataVersion3::FloatFxEventBaseData>) -> i32 = "AddEventAndGetIndex";
            inst fn AddEventAndGetIndex_IntFxEventBaseData1(e: __il::Gc<crate::BeatmapSaveDataVersion3::IntFxEventBaseData>) -> i32 = "AddEventAndGetIndex";
            ctor fn New_0();
            ctor fn New_List_1_List_1_1(intFxEventBaseData: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::BeatmapSaveDataVersion3::IntFxEventBaseData>>>, floatFxEventBaseData: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::BeatmapSaveDataVersion3::FloatFxEventBaseData>>>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_List_1_List_1_1(intFxEventBaseData: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::BeatmapSaveDataVersion3::IntFxEventBaseData>>>, floatFxEventBaseData: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::BeatmapSaveDataVersion3::FloatFxEventBaseData>>>) = ".ctor";
            inst fn get_floatEventsList() -> __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::BeatmapSaveDataVersion3::FloatFxEventBaseData>>>;
            inst fn get_intEventsList() -> __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::BeatmapSaveDataVersion3::IntFxEventBaseData>>>;
        }
    }
}
