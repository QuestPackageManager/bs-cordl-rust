use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapEventDataBoxGroupLists")]
cordl_type! {
    #[il2cpp("", "BeatmapEventDataBoxGroupLists", feature = "BeatmapEventDataBoxGroupLists")]
    class BeatmapEventDataBoxGroupLists: __il::Il2CppObject {
        fields {
            pub _beatmapEventDataBoxGroupListDict: __il::Gc<crate::System::Collections::Generic::Dictionary_2<i32, __il::Gc<crate::GlobalNamespace::BeatmapEventDataBoxGroupList>>>,
            pub _beatmapData: __il::Gc<crate::GlobalNamespace::BeatmapData>,
            pub _beatToTimeConverter: __il::Gc<crate::GlobalNamespace::IBeatToTimeConverter>,
            pub _updateBeatmapDataOnInsert: bool,
            pub _lightEventConverter: __il::Gc<crate::GlobalNamespace::IBeatmapLightEventConverter>,
        }
        methods {
            inst fn Insert(groupId: i32, beatmapEventDataBoxGroup: __il::Gc<crate::GlobalNamespace::BeatmapEventDataBoxGroup>) -> __il::Gc<crate::System::Collections::Generic::LinkedListNode_1<__il::Gc<crate::GlobalNamespace::BeatmapEventDataBoxGroup>>>;
            ctor fn New(beatmapData: __il::Gc<crate::GlobalNamespace::BeatmapData>, beatToTimeConverter: __il::Gc<crate::GlobalNamespace::IBeatToTimeConverter>, updateBeatmapDataOnInsert: bool, lightEventConverter: __il::Gc<crate::GlobalNamespace::IBeatmapLightEventConverter>);
            inst fn Remove(groupId: i32, nodeToDelete: __il::Gc<crate::System::Collections::Generic::LinkedListNode_1<__il::Gc<crate::GlobalNamespace::BeatmapEventDataBoxGroup>>>);
            inst fn SyncWithBeatmapData();
            inst fn ToggleUpdateBeatmapDataOnInsert(enableUpdateOnInsert: bool);
            inst fn _ctor(beatmapData: __il::Gc<crate::GlobalNamespace::BeatmapData>, beatToTimeConverter: __il::Gc<crate::GlobalNamespace::IBeatToTimeConverter>, updateBeatmapDataOnInsert: bool, lightEventConverter: __il::Gc<crate::GlobalNamespace::IBeatmapLightEventConverter>) = ".ctor";
        }
    }
}
