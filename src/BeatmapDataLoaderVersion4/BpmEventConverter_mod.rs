use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapDataLoaderVersion4+BpmEventConverter")]
cordl_type! {
    #[il2cpp("BeatmapDataLoaderVersion4", "BpmEventConverter", feature = "BeatmapDataLoaderVersion4+BpmEventConverter")]
    class BpmEventConverter: crate::GlobalNamespace::BeatToTimeConverter {
        fields {
            pub _songFrequency: i32,
        }
        methods {
            inst fn Convert(bpmData: __il::Gc<crate::BeatmapLevelSaveDataVersion4::BpmData>) -> __il::Gc<crate::GlobalNamespace::BeatmapEventData>;
            ctor fn New(songFrequency: i32, bpmTimeProcessor: __il::Gc<crate::GlobalNamespace::BpmTimeProcessor>);
            inst fn _ctor(songFrequency: i32, bpmTimeProcessor: __il::Gc<crate::GlobalNamespace::BpmTimeProcessor>) = ".ctor";
        }
    }
}
