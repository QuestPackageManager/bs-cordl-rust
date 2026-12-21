use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultipleSortedBeatmapObjectsListsEnumerator_1")]
cordl_type! {
    #[il2cpp("", "MultipleSortedBeatmapObjectsListsEnumerator`1", feature = "MultipleSortedBeatmapObjectsListsEnumerator_1")]
    class MultipleSortedBeatmapObjectsListsEnumerator_1<T>: __il::Il2CppObject {
        implements {
            crate::System::Collections::IEnumerable,
        }
        fields {
            pub _priorityQueue: __il::Gc<crate::Priority_Queue::StablePriorityQueue_1<__il::Gc<crate::GlobalNamespace::MultipleSortedBeatmapObjectsListsEnumerator_1_BeatmapObjectListNode<T>>>>,
        }
        types {
            #[cfg(feature = "MultipleSortedBeatmapObjectsListsEnumerator_1+BeatmapObjectListNode")]
            pub BeatmapObjectListNode = crate::GlobalNamespace::MultipleSortedBeatmapObjectsListsEnumerator_1_BeatmapObjectListNode<T>;
        }
        methods {
            inst fn GetEnumerator() -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<crate::System::ValueTuple_2<T, i32>>>;
            ctor fn New(dataList: __il::Gc<__il::Il2CppArray<crate::System::ValueTuple_2<__il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<T>>, i32>>>);
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            inst fn _ctor(dataList: __il::Gc<__il::Il2CppArray<crate::System::ValueTuple_2<__il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<T>>, i32>>>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_MultipleSortedBeatmapObjectsListsEnumerator_1+BeatmapObjectListNode")]
cordl_type! {
    #[il2cpp("", "MultipleSortedBeatmapObjectsListsEnumerator`1/BeatmapObjectListNode", feature = "MultipleSortedBeatmapObjectsListsEnumerator_1+BeatmapObjectListNode")]
    class MultipleSortedBeatmapObjectsListsEnumerator_1_BeatmapObjectListNode<T>: crate::Priority_Queue::StablePriorityQueueNode {
        fields {
            pub _dataList: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<T>>,
            pub _typeId: i32,
            pub _idx: i32,
        }
        methods {
            inst fn MoveToNextItem() -> bool;
            ctor fn New(dataList: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<T>>, typeId: i32);
            inst fn _ctor(dataList: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<T>>, typeId: i32) = ".ctor";
            inst fn get_typeId() -> i32;
            inst fn get_value() -> T;
        }
    }
}
