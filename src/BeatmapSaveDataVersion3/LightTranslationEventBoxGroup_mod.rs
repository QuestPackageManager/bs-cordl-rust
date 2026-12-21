use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapSaveDataVersion3+LightTranslationEventBoxGroup")]
cordl_type! {
    #[il2cpp("BeatmapSaveDataVersion3", "LightTranslationEventBoxGroup", feature = "BeatmapSaveDataVersion3+LightTranslationEventBoxGroup")]
    class LightTranslationEventBoxGroup: crate::BeatmapSaveDataVersion3::EventBoxGroup_1<__il::Gc<crate::BeatmapSaveDataVersion3::LightTranslationEventBox>> {
        methods {
            inst fn CopyWith(newBeat: crate::System::Nullable_1<f32>, newGroupId: crate::System::Nullable_1<i32>) -> __il::Gc<crate::BeatmapSaveDataVersion3::LightTranslationEventBoxGroup>;
            ctor fn New(beat: f32, groupId: i32, eventBoxes: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::BeatmapSaveDataVersion3::LightTranslationEventBox>>>);
            inst fn _ctor(beat: f32, groupId: i32, eventBoxes: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::BeatmapSaveDataVersion3::LightTranslationEventBox>>>) = ".ctor";
        }
    }
}
