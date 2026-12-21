use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapSaveDataVersion3+LightColorEventBoxGroup")]
cordl_type! {
    #[il2cpp("BeatmapSaveDataVersion3", "LightColorEventBoxGroup", feature = "BeatmapSaveDataVersion3+LightColorEventBoxGroup")]
    class LightColorEventBoxGroup: crate::BeatmapSaveDataVersion3::EventBoxGroup_1<__il::Gc<crate::BeatmapSaveDataVersion3::LightColorEventBox>> {
        methods {
            inst fn CopyWith(newBeat: crate::System::Nullable_1<f32>, newGroupId: crate::System::Nullable_1<i32>) -> __il::Gc<crate::BeatmapSaveDataVersion3::LightColorEventBoxGroup>;
            ctor fn New(beat: f32, groupId: i32, eventBoxes: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::BeatmapSaveDataVersion3::LightColorEventBox>>>);
            inst fn _ctor(beat: f32, groupId: i32, eventBoxes: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::BeatmapSaveDataVersion3::LightColorEventBox>>>) = ".ctor";
        }
    }
}
