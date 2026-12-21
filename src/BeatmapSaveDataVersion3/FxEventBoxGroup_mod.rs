use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapSaveDataVersion3+FxEventBoxGroup")]
cordl_type! {
    #[il2cpp("BeatmapSaveDataVersion3", "FxEventBoxGroup", feature = "BeatmapSaveDataVersion3+FxEventBoxGroup")]
    class FxEventBoxGroup: crate::BeatmapSaveDataVersion3::EventBoxGroup_1<__il::Gc<crate::BeatmapSaveDataVersion3::FxEventBox>> {
        fields {
            pub t: crate::BeatmapSaveDataVersion3::FxEventType,
        }
        methods {
            ctor fn New(beat: f32, groupId: i32, _cordl_type: crate::BeatmapSaveDataVersion3::FxEventType, eventBoxes: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::BeatmapSaveDataVersion3::FxEventBox>>>);
            inst fn _ctor(beat: f32, groupId: i32, _cordl_type: crate::BeatmapSaveDataVersion3::FxEventType, eventBoxes: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::BeatmapSaveDataVersion3::FxEventBox>>>) = ".ctor";
            inst fn get_type() -> crate::BeatmapSaveDataVersion3::FxEventType;
        }
    }
}
