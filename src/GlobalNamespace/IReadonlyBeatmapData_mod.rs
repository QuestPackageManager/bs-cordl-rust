use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IReadonlyBeatmapData")]
cordl_type! {
    #[il2cpp("", "IReadonlyBeatmapData", feature = "IReadonlyBeatmapData")]
    interface IReadonlyBeatmapData, contract = IReadonlyBeatmapData_Methods {
        methods {
            virtual(8) fn GetBeatmapDataItems<T>(subtypeGroupIdentifier: i32) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>;
            virtual(15) fn GetCopy() -> __il::Gc<crate::GlobalNamespace::BeatmapData>;
            virtual(16) fn GetFilteredCopy(processDataItem: __il::Gc<crate::System::Func_2<__il::Gc<crate::GlobalNamespace::BeatmapDataItem>, __il::Gc<crate::GlobalNamespace::BeatmapDataItem>>>) -> __il::Gc<crate::GlobalNamespace::BeatmapData>;
            virtual(17) fn IsBasicEventSpecialKeywordEnabled(keyword: __il::Gc<__il::Il2CppString>) -> bool;
            virtual(9) fn add_beatmapEventDataWasInsertedEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::BeatmapEventData>, __il::Gc<crate::System::Collections::Generic::LinkedListNode_1<__il::Gc<crate::GlobalNamespace::BeatmapDataItem>>>>>);
            virtual(13) fn add_beatmapEventDataWasRemovedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::BeatmapEventData>>>);
            virtual(11) fn add_beatmapEventDataWillBeRemovedEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::BeatmapEventData>, __il::Gc<crate::System::Collections::Generic::LinkedListNode_1<__il::Gc<crate::GlobalNamespace::BeatmapDataItem>>>>>);
            virtual(7) fn get_allBeatmapDataItems() -> __il::Gc<crate::System::Collections::Generic::LinkedList_1<__il::Gc<crate::GlobalNamespace::BeatmapDataItem>>>;
            virtual(0) fn get_areValid() -> bool;
            virtual(5) fn get_bombsCount() -> i32;
            virtual(2) fn get_cuttableNotesCount() -> i32;
            virtual(3) fn get_cuttableScoringObjectsCount() -> i32;
            virtual(1) fn get_numberOfLines() -> i32;
            virtual(4) fn get_obstaclesCount() -> i32;
            virtual(6) fn get_specialBasicBeatmapEventKeywords() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<__il::Il2CppString>>>;
            virtual(10) fn remove_beatmapEventDataWasInsertedEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::BeatmapEventData>, __il::Gc<crate::System::Collections::Generic::LinkedListNode_1<__il::Gc<crate::GlobalNamespace::BeatmapDataItem>>>>>);
            virtual(14) fn remove_beatmapEventDataWasRemovedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::BeatmapEventData>>>);
            virtual(12) fn remove_beatmapEventDataWillBeRemovedEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::BeatmapEventData>, __il::Gc<crate::System::Collections::Generic::LinkedListNode_1<__il::Gc<crate::GlobalNamespace::BeatmapDataItem>>>>>);
        }
    }
}
