use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapSaveDataVersion3+EventBoxGroup_1")]
cordl_type! {
    #[il2cpp("BeatmapSaveDataVersion3", "EventBoxGroup`1", feature = "BeatmapSaveDataVersion3+EventBoxGroup_1")]
    class EventBoxGroup_1<T>: crate::BeatmapSaveDataVersion3::EventBoxGroup {
        fields {
            pub e: __il::Gc<crate::System::Collections::Generic::List_1<T>>,
        }
        methods {
            ctor fn New(beat: f32, groupId: i32, eventBoxes: __il::Gc<crate::System::Collections::Generic::List_1<T>>);
            inst fn _ctor(beat: f32, groupId: i32, eventBoxes: __il::Gc<crate::System::Collections::Generic::List_1<T>>) = ".ctor";
            virtual(7) fn get_baseEventBoxes() -> __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::BeatmapSaveDataVersion3::EventBox>>>;
            inst fn get_eventBoxes() -> __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<T>>;
        }
    }
}
