use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapDataZenModeTransform")]
cordl_type! {
    #[il2cpp("", "BeatmapDataZenModeTransform", feature = "BeatmapDataZenModeTransform")]
    class BeatmapDataZenModeTransform: __il::Il2CppObject {
        methods {
            static fn CreateTransformedData(beatmapData: __il::Gc<crate::GlobalNamespace::IReadonlyBeatmapData>) -> __il::Gc<crate::GlobalNamespace::IReadonlyBeatmapData>;
            static fn _CreateTransformedData_g__ProcessData_0_0(beatmapDataItem: __il::Gc<crate::GlobalNamespace::BeatmapDataItem>) -> __il::Gc<crate::GlobalNamespace::BeatmapDataItem> = "<CreateTransformedData>g__ProcessData|0_0";
        }
    }
}
