use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LightColorBeatmapEventDataProcessor")]
cordl_type! {
    #[il2cpp("", "LightColorBeatmapEventDataProcessor", feature = "LightColorBeatmapEventDataProcessor")]
    class LightColorBeatmapEventDataProcessor: crate::GlobalNamespace::BeatmapEventDataProcessor_1<__il::Gc<crate::GlobalNamespace::LightColorBeatmapEventData>> {
        methods {
            ctor fn New();
            virtual(7) fn ProcessBeforeDeleteEventDataInternal(nodeToDelete: __il::Gc<crate::System::Collections::Generic::LinkedListNode_1<__il::Gc<crate::GlobalNamespace::BeatmapDataItem>>>);
            virtual(6) fn ProcessInsertedEventDataInternal(insertedNode: __il::Gc<crate::System::Collections::Generic::LinkedListNode_1<__il::Gc<crate::GlobalNamespace::BeatmapDataItem>>>);
            inst fn _ctor() = ".ctor";
        }
    }
}
