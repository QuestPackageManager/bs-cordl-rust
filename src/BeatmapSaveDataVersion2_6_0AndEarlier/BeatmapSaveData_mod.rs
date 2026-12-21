use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapSaveDataVersion2_6_0AndEarlier+BeatmapSaveData")]
cordl_type! {
    #[il2cpp("BeatmapSaveDataVersion2_6_0AndEarlier", "BeatmapSaveData", feature = "BeatmapSaveDataVersion2_6_0AndEarlier+BeatmapSaveData")]
    class BeatmapSaveData: __il::Il2CppObject {
        fields {
            pub _version: __il::Gc<__il::Il2CppString>,
            pub _events: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::BeatmapSaveDataVersion2_6_0AndEarlier::EventData>>>,
            pub _notes: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::BeatmapSaveDataVersion2_6_0AndEarlier::NoteData>>>,
            pub _sliders: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::BeatmapSaveDataVersion2_6_0AndEarlier::SliderData>>>,
            pub _waypoints: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::BeatmapSaveDataVersion2_6_0AndEarlier::WaypointData>>>,
            pub _obstacles: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::BeatmapSaveDataVersion2_6_0AndEarlier::ObstacleData>>>,
            pub _specialEventsKeywordFilters: __il::Gc<crate::BeatmapSaveDataVersion2_6_0AndEarlier::SpecialEventKeywordFiltersData>,
        }
        consts {
            kCurrentVersion: &'static str = "2.6.0";
        }
        methods {
            inst fn ConvertBeatmapSaveDataPreV2_5_0Inline();
            ctor fn New(events: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::BeatmapSaveDataVersion2_6_0AndEarlier::EventData>>>, notes: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::BeatmapSaveDataVersion2_6_0AndEarlier::NoteData>>>, sliders: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::BeatmapSaveDataVersion2_6_0AndEarlier::SliderData>>>, waypoints: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::BeatmapSaveDataVersion2_6_0AndEarlier::WaypointData>>>, obstacles: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::BeatmapSaveDataVersion2_6_0AndEarlier::ObstacleData>>>, specialEventsKeywordFilters: __il::Gc<crate::BeatmapSaveDataVersion2_6_0AndEarlier::SpecialEventKeywordFiltersData>);
            inst fn _ctor(events: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::BeatmapSaveDataVersion2_6_0AndEarlier::EventData>>>, notes: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::BeatmapSaveDataVersion2_6_0AndEarlier::NoteData>>>, sliders: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::BeatmapSaveDataVersion2_6_0AndEarlier::SliderData>>>, waypoints: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::BeatmapSaveDataVersion2_6_0AndEarlier::WaypointData>>>, obstacles: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::BeatmapSaveDataVersion2_6_0AndEarlier::ObstacleData>>>, specialEventsKeywordFilters: __il::Gc<crate::BeatmapSaveDataVersion2_6_0AndEarlier::SpecialEventKeywordFiltersData>) = ".ctor";
            inst fn get_events() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::BeatmapSaveDataVersion2_6_0AndEarlier::EventData>>>;
            inst fn get_notes() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::BeatmapSaveDataVersion2_6_0AndEarlier::NoteData>>>;
            inst fn get_obstacles() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::BeatmapSaveDataVersion2_6_0AndEarlier::ObstacleData>>>;
            inst fn get_sliders() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::BeatmapSaveDataVersion2_6_0AndEarlier::SliderData>>>;
            inst fn get_specialEventsKeywordFilters() -> __il::Gc<crate::BeatmapSaveDataVersion2_6_0AndEarlier::SpecialEventKeywordFiltersData>;
            inst fn get_version() -> __il::Gc<__il::Il2CppString>;
            inst fn get_waypoints() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::BeatmapSaveDataVersion2_6_0AndEarlier::WaypointData>>>;
        }
    }
}
