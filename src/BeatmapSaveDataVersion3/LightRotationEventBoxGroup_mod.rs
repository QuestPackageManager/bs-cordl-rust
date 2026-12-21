use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapSaveDataVersion3+LightRotationEventBoxGroup")]
cordl_type! {
    #[il2cpp("BeatmapSaveDataVersion3", "LightRotationEventBoxGroup", feature = "BeatmapSaveDataVersion3+LightRotationEventBoxGroup")]
    class LightRotationEventBoxGroup: crate::BeatmapSaveDataVersion3::EventBoxGroup_1<__il::Gc<crate::BeatmapSaveDataVersion3::LightRotationEventBox>> {
        methods {
            inst fn CopyWith(newBeat: crate::System::Nullable_1<f32>, newGroupId: crate::System::Nullable_1<i32>) -> __il::Gc<crate::BeatmapSaveDataVersion3::LightRotationEventBoxGroup>;
            ctor fn New(beat: f32, groupId: i32, eventBoxes: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::BeatmapSaveDataVersion3::LightRotationEventBox>>>);
            inst fn _ctor(beat: f32, groupId: i32, eventBoxes: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::BeatmapSaveDataVersion3::LightRotationEventBox>>>) = ".ctor";
        }
    }
}
