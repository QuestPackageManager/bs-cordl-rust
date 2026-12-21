use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapData")]
cordl_type! {
    #[il2cpp("", "BeatmapData", feature = "BeatmapData")]
    class BeatmapData: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::IReadonlyBeatmapData,
        }
        fields {
            pub _updateAllBeatmapDataOnInsert_k__BackingField: bool,
            pub _cuttableNotesCount_k__BackingField: i32,
            pub _cuttableScoringObjectsCount_k__BackingField: i32,
            pub _obstaclesCount_k__BackingField: i32,
            pub _bombsCount_k__BackingField: i32,
            pub beatmapEventDataWasInsertedEvent: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::BeatmapEventData>, __il::Gc<crate::System::Collections::Generic::LinkedListNode_1<__il::Gc<crate::GlobalNamespace::BeatmapDataItem>>>>>,
            pub beatmapEventDataWillBeRemovedEvent: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::BeatmapEventData>, __il::Gc<crate::System::Collections::Generic::LinkedListNode_1<__il::Gc<crate::GlobalNamespace::BeatmapDataItem>>>>>,
            pub beatmapEventDataWasRemovedEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::BeatmapEventData>>>,
            pub _allBeatmapData: __il::Gc<crate::GlobalNamespace::ISortedList_1<__il::Gc<crate::GlobalNamespace::BeatmapDataItem>>>,
            pub _allBeatmapDataItemToNodeMap: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::GlobalNamespace::BeatmapDataItem>, __il::Gc<crate::System::Collections::Generic::LinkedListNode_1<__il::Gc<crate::GlobalNamespace::BeatmapDataItem>>>>>,
            pub _beatmapDataItemsPerTypeAndId: __il::Gc<crate::GlobalNamespace::BeatmapDataSortedListForTypeAndIds_1<__il::Gc<crate::GlobalNamespace::BeatmapDataItem>>>,
            pub _numberOfLines: i32,
            pub _specialBasicBeatmapEventKeywords: __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<__il::Il2CppString>>>,
            pub _beatmapObjectsInTimeRowProcessor: __il::Gc<crate::GlobalNamespace::BeatmapObjectsInTimeRowProcessor>,
            pub _prevAddedBeatmapObjectDataTime: f32,
            pub _isCreatingFilteredCopy: bool,
        }
        consts {
            kDefaultNumberOfLines: i32 = 4i32;
        }
        types {
            #[cfg(feature = "BeatmapData+BeatmapDataBinaryHeapItem")]
            pub BeatmapDataBinaryHeapItem = crate::GlobalNamespace::BeatmapData_BeatmapDataBinaryHeapItem;
        }
        methods {
            inst fn AddBeatmapObjectData(beatmapObjectData: __il::Gc<crate::GlobalNamespace::BeatmapObjectData>);
            inst fn AddBeatmapObjectDataInOrder(beatmapObjectData: __il::Gc<crate::GlobalNamespace::BeatmapObjectData>);
            inst fn AddSpecialBasicBeatmapEventKeyword(specialBasicBeatmapEventKeyword: __il::Gc<__il::Il2CppString>);
            inst fn GetBeatmapDataItems<T>(subtypeGroupIdentifier: i32) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>;
            inst fn GetBeatmapDataItemsCount<T>(subtypeGroupIdentifier: i32) -> i32;
            inst fn GetBeatmapDataItemsMerged<T>(subtypeGroupIdentifiers: __il::Gc<__il::Il2CppArray<i32>>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>;
            inst fn GetBeatmapDataItemsMergedCount<T>(subtypeGroupIdentifiers: __il::Gc<__il::Il2CppArray<i32>>) -> i32;
            inst fn GetCopy() -> __il::Gc<crate::GlobalNamespace::BeatmapData>;
            inst fn GetFilteredCopy(processDataItem: __il::Gc<crate::System::Func_2<__il::Gc<crate::GlobalNamespace::BeatmapDataItem>, __il::Gc<crate::GlobalNamespace::BeatmapDataItem>>>) -> __il::Gc<crate::GlobalNamespace::BeatmapData>;
            inst fn InsertBeatmapEventData(beatmapEventData: __il::Gc<crate::GlobalNamespace::BeatmapEventData>);
            inst fn InsertBeatmapEventDataInOrder(beatmapEventData: __il::Gc<crate::GlobalNamespace::BeatmapEventData>);
            inst fn InsertToAllBeatmapData(beatmapDataItem: __il::Gc<crate::GlobalNamespace::BeatmapDataItem>, node: __il::Gc<crate::System::Collections::Generic::LinkedListNode_1<__il::Gc<crate::GlobalNamespace::BeatmapDataItem>>>) -> __il::Gc<crate::System::Collections::Generic::LinkedListNode_1<__il::Gc<crate::GlobalNamespace::BeatmapDataItem>>>;
            inst fn IsBasicEventSpecialKeywordEnabled(keyword: __il::Gc<__il::Il2CppString>) -> bool;
            ctor fn New(numberOfLines: i32);
            inst fn ProcessAndSortBeatmapData();
            inst fn ProcessRemainingData();
            inst fn RemoveBeatmapEventData(beatmapEventData: __il::Gc<crate::GlobalNamespace::BeatmapEventData>);
            inst fn _ctor(numberOfLines: i32) = ".ctor";
            inst fn add_beatmapEventDataWasInsertedEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::BeatmapEventData>, __il::Gc<crate::System::Collections::Generic::LinkedListNode_1<__il::Gc<crate::GlobalNamespace::BeatmapDataItem>>>>>);
            inst fn add_beatmapEventDataWasRemovedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::BeatmapEventData>>>);
            inst fn add_beatmapEventDataWillBeRemovedEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::BeatmapEventData>, __il::Gc<crate::System::Collections::Generic::LinkedListNode_1<__il::Gc<crate::GlobalNamespace::BeatmapDataItem>>>>>);
            inst fn get_allBeatmapDataItems() -> __il::Gc<crate::System::Collections::Generic::LinkedList_1<__il::Gc<crate::GlobalNamespace::BeatmapDataItem>>>;
            inst fn get_areValid() -> bool;
            inst fn get_bombsCount() -> i32;
            inst fn get_cuttableNotesCount() -> i32;
            inst fn get_cuttableScoringObjectsCount() -> i32;
            inst fn get_numberOfLines() -> i32;
            inst fn get_obstaclesCount() -> i32;
            inst fn get_specialBasicBeatmapEventKeywords() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<__il::Il2CppString>>>;
            inst fn get_updateAllBeatmapDataOnInsert() -> bool;
            inst fn remove_beatmapEventDataWasInsertedEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::BeatmapEventData>, __il::Gc<crate::System::Collections::Generic::LinkedListNode_1<__il::Gc<crate::GlobalNamespace::BeatmapDataItem>>>>>);
            inst fn remove_beatmapEventDataWasRemovedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::BeatmapEventData>>>);
            inst fn remove_beatmapEventDataWillBeRemovedEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::BeatmapEventData>, __il::Gc<crate::System::Collections::Generic::LinkedListNode_1<__il::Gc<crate::GlobalNamespace::BeatmapDataItem>>>>>);
            inst fn set_bombsCount(value: i32);
            inst fn set_cuttableNotesCount(value: i32);
            inst fn set_cuttableScoringObjectsCount(value: i32);
            inst fn set_obstaclesCount(value: i32);
            inst fn set_updateAllBeatmapDataOnInsert(value: bool);
        }
    }
}
#[cfg(feature = "cordl_class_BeatmapData+BeatmapDataBinaryHeapItem")]
cordl_type! {
    #[il2cpp("", "BeatmapData/BeatmapDataBinaryHeapItem", feature = "BeatmapData+BeatmapDataBinaryHeapItem")]
    class BeatmapData_BeatmapDataBinaryHeapItem: __il::Il2CppObject {
        implements {
            crate::System::IComparable_1<__il::Gc<crate::GlobalNamespace::BeatmapData_BeatmapDataBinaryHeapItem>>,
        }
        fields {
            pub node: __il::Gc<crate::System::Collections::Generic::LinkedListNode_1<__il::Gc<crate::GlobalNamespace::BeatmapDataItem>>>,
        }
        methods {
            inst fn CompareTo(other: __il::Gc<crate::GlobalNamespace::BeatmapData_BeatmapDataBinaryHeapItem>) -> i32;
            ctor fn New(node: __il::Gc<crate::System::Collections::Generic::LinkedListNode_1<__il::Gc<crate::GlobalNamespace::BeatmapDataItem>>>);
            inst fn _ctor(node: __il::Gc<crate::System::Collections::Generic::LinkedListNode_1<__il::Gc<crate::GlobalNamespace::BeatmapDataItem>>>) = ".ctor";
        }
    }
}
