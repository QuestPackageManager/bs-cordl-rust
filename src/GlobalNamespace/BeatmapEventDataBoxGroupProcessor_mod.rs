use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapEventDataBoxGroupProcessor")]
cordl_type! {
    #[il2cpp("", "BeatmapEventDataBoxGroupProcessor", feature = "BeatmapEventDataBoxGroupProcessor")]
    class BeatmapEventDataBoxGroupProcessor: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::ISortedListItemProcessor_1<__il::Gc<crate::GlobalNamespace::BeatmapEventDataBoxGroup>>,
        }
        fields {
            pub _dirtyBoxGroups: __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<crate::GlobalNamespace::BeatmapEventDataBoxGroup>>>,
        }
        methods {
            inst fn ClearDirtyData();
            ctor fn New();
            inst fn ProcessBeforeDeleteData(nodeToDelete: __il::Gc<crate::System::Collections::Generic::LinkedListNode_1<__il::Gc<crate::GlobalNamespace::BeatmapEventDataBoxGroup>>>);
            inst fn ProcessInsertedData(insertedNode: __il::Gc<crate::System::Collections::Generic::LinkedListNode_1<__il::Gc<crate::GlobalNamespace::BeatmapEventDataBoxGroup>>>);
            inst fn _ctor() = ".ctor";
            inst fn get_dirtyBoxGroups() -> __il::Gc<crate::System::Collections::Generic::IReadOnlyCollection_1<__il::Gc<crate::GlobalNamespace::BeatmapEventDataBoxGroup>>>;
        }
    }
}
