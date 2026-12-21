use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapDataAddTestSlidersTransform")]
cordl_type! {
    #[il2cpp("", "BeatmapDataAddTestSlidersTransform", feature = "BeatmapDataAddTestSlidersTransform")]
    class BeatmapDataAddTestSlidersTransform: __il::Il2CppObject {
        consts {
            kMaxTimeDiff: f32 = 2f32;
        }
        methods {
            static fn CreateTransformedData(beatmapData: __il::Gc<crate::GlobalNamespace::IReadonlyBeatmapData>) -> __il::Gc<crate::GlobalNamespace::IReadonlyBeatmapData>;
            static fn FindNextSameColorTypeNote(beatmapDataItems: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::GlobalNamespace::BeatmapDataItem>>>, startIndex: i32, colorType: crate::GlobalNamespace::ColorType) -> __il::Gc<crate::GlobalNamespace::NoteData>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
