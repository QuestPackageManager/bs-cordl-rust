use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapEventDataProcessor_1")]
cordl_type! {
    #[il2cpp("", "BeatmapEventDataProcessor`1", feature = "BeatmapEventDataProcessor_1")]
    class BeatmapEventDataProcessor_1<T>: __il::Il2CppObject, contract = BeatmapEventDataProcessor_1_Methods {
        implements {
            crate::GlobalNamespace::ISortedListItemProcessor_1<__il::Gc<crate::GlobalNamespace::BeatmapDataItem>>,
        }
        methods {
            ctor fn New();
            inst fn ProcessBeforeDeleteData(nodeToDelete: __il::Gc<crate::System::Collections::Generic::LinkedListNode_1<__il::Gc<crate::GlobalNamespace::BeatmapDataItem>>>);
            static fn ProcessBeforeDeleteEventDataCommon(nodeToDelete: __il::Gc<crate::System::Collections::Generic::LinkedListNode_1<__il::Gc<crate::GlobalNamespace::BeatmapDataItem>>>);
            virtual(7) fn ProcessBeforeDeleteEventDataInternal(nodeToDelete: __il::Gc<crate::System::Collections::Generic::LinkedListNode_1<__il::Gc<crate::GlobalNamespace::BeatmapDataItem>>>);
            inst fn ProcessInsertedData(insertedNode: __il::Gc<crate::System::Collections::Generic::LinkedListNode_1<__il::Gc<crate::GlobalNamespace::BeatmapDataItem>>>);
            static fn ProcessInsertedEventDataCommon(insertedNode: __il::Gc<crate::System::Collections::Generic::LinkedListNode_1<__il::Gc<crate::GlobalNamespace::BeatmapDataItem>>>);
            virtual(6) fn ProcessInsertedEventDataInternal(insertedNode: __il::Gc<crate::System::Collections::Generic::LinkedListNode_1<__il::Gc<crate::GlobalNamespace::BeatmapDataItem>>>);
            inst fn _ctor() = ".ctor";
        }
    }
}
