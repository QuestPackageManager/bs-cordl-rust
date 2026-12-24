use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_FloatFxBeatmapEventDataProcessor_1")]
cordl_type! {
    #[il2cpp("", "FloatFxBeatmapEventDataProcessor`1", feature = "FloatFxBeatmapEventDataProcessor_1")]
    class FloatFxBeatmapEventDataProcessor_1<T>: crate::GlobalNamespace::BeatmapEventDataProcessor_1<T>, contract = FloatFxBeatmapEventDataProcessor_1_Methods {
        methods {
            ctor fn New();
            virtual(7) fn ProcessBeforeDeleteEventDataInternal(nodeToDelete: __il::Gc<crate::System::Collections::Generic::LinkedListNode_1<__il::Gc<crate::GlobalNamespace::BeatmapDataItem>>>);
            virtual(6) fn ProcessInsertedEventDataInternal(insertedNode: __il::Gc<crate::System::Collections::Generic::LinkedListNode_1<__il::Gc<crate::GlobalNamespace::BeatmapDataItem>>>);
            abstract(8) fn UpdateByOther(current: T, other: T);
            inst fn _ctor() = ".ctor";
        }
    }
}
