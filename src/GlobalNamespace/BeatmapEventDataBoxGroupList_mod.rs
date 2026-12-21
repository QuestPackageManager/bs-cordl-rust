use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapEventDataBoxGroupList")]
cordl_type! {
    #[il2cpp("", "BeatmapEventDataBoxGroupList", feature = "BeatmapEventDataBoxGroupList")]
    class BeatmapEventDataBoxGroupList: __il::Il2CppObject {
        fields {
            pub updateBeatmapDataOnInsert: bool,
            pub _beatmapEventDataBoxGroupProcessor: __il::Gc<crate::GlobalNamespace::BeatmapEventDataBoxGroupProcessor>,
            pub _sortedList: __il::Gc<crate::GlobalNamespace::SortedList_2<__il::Gc<crate::GlobalNamespace::BeatmapEventDataBoxGroup>, __il::Gc<crate::GlobalNamespace::BeatmapEventDataBoxGroup>>>,
            pub _groupId: i32,
            pub _beatmapData: __il::Gc<crate::GlobalNamespace::BeatmapData>,
            pub _beatToTimeConverter: __il::Gc<crate::GlobalNamespace::IBeatToTimeConverter>,
            pub _lightEventConverter: __il::Gc<crate::GlobalNamespace::IBeatmapLightEventConverter>,
            pub _nonSyncedInsertsExist: bool,
        }
        methods {
            inst fn Insert(beatmapEventDataBoxGroup: __il::Gc<crate::GlobalNamespace::BeatmapEventDataBoxGroup>) -> __il::Gc<crate::System::Collections::Generic::LinkedListNode_1<__il::Gc<crate::GlobalNamespace::BeatmapEventDataBoxGroup>>>;
            ctor fn New(groupId: i32, beatmapData: __il::Gc<crate::GlobalNamespace::BeatmapData>, beatToTimeConverter: __il::Gc<crate::GlobalNamespace::IBeatToTimeConverter>, lightEventConverter: __il::Gc<crate::GlobalNamespace::IBeatmapLightEventConverter>);
            static fn NoDomainReloadInit();
            inst fn Remove(nodeToDelete: __il::Gc<crate::System::Collections::Generic::LinkedListNode_1<__il::Gc<crate::GlobalNamespace::BeatmapEventDataBoxGroup>>>);
            inst fn SyncDirtyElementsWithBeatmapData();
            inst fn SyncWithBeatmapData();
            inst fn _ctor(groupId: i32, beatmapData: __il::Gc<crate::GlobalNamespace::BeatmapData>, beatToTimeConverter: __il::Gc<crate::GlobalNamespace::IBeatToTimeConverter>, lightEventConverter: __il::Gc<crate::GlobalNamespace::IBeatmapLightEventConverter>) = ".ctor";
        }
    }
}
