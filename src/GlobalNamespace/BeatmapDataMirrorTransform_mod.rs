use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapDataMirrorTransform")]
cordl_type! {
    #[il2cpp("", "BeatmapDataMirrorTransform", feature = "BeatmapDataMirrorTransform")]
    class BeatmapDataMirrorTransform: __il::Il2CppObject {
        methods {
            static fn CreateTransformedData(beatmapData: __il::Gc<crate::GlobalNamespace::IReadonlyBeatmapData>) -> __il::Gc<crate::GlobalNamespace::IReadonlyBeatmapData>;
        }
    }
}
