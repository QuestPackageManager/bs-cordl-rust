use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapSaveDataVersion3+EventBoxGroup")]
cordl_type! {
    #[il2cpp("BeatmapSaveDataVersion3", "EventBoxGroup", feature = "BeatmapSaveDataVersion3+EventBoxGroup")]
    class EventBoxGroup: crate::BeatmapSaveDataVersion3::BeatmapSaveDataItem, fields_at = 0x14, contract = EventBoxGroup_Methods {
        fields {
            pub g: i32,
        }
        methods {
            ctor fn New(beat: f32, groupId: i32);
            inst fn _ctor(beat: f32, groupId: i32) = ".ctor";
            abstract(7) fn get_baseEventBoxes() -> __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::BeatmapSaveDataVersion3::EventBox>>>;
            inst fn get_groupId() -> i32;
        }
    }
}
