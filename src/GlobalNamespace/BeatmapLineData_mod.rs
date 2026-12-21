use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapLineData")]
cordl_type! {
    #[il2cpp("", "BeatmapLineData", feature = "BeatmapLineData")]
    class BeatmapLineData: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::IReadonlyBeatmapLineData,
        }
        fields {
            pub _beatmapObjectsData: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::BeatmapObjectData>>>,
        }
        methods {
            inst fn AddBeatmapObjectData(beatmapObjectData: __il::Gc<crate::GlobalNamespace::BeatmapObjectData>);
            ctor fn New_List_1_1(beatmapObjectData: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::BeatmapObjectData>>>);
            ctor fn New_i32_0(initialCapacity: i32);
            inst fn _ctor_List_1_1(beatmapObjectData: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::BeatmapObjectData>>>) = ".ctor";
            inst fn _ctor_i32_0(initialCapacity: i32) = ".ctor";
            inst fn get_beatmapObjectsData() -> __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::GlobalNamespace::BeatmapObjectData>>>;
        }
    }
}
