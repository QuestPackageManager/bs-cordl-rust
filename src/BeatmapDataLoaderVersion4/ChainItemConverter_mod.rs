use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapDataLoaderVersion4+ChainItemConverter")]
cordl_type! {
    #[il2cpp("BeatmapDataLoaderVersion4", "ChainItemConverter", feature = "BeatmapDataLoaderVersion4+ChainItemConverter")]
    class ChainItemConverter: crate::GlobalNamespace::BeatToTimeConverter {
        fields {
            pub _colorNotes: __il::Gc<__il::Il2CppArray<crate::BeatmapSaveDataVersion4::ColorNote>>,
            pub _chains: __il::Gc<__il::Il2CppArray<crate::BeatmapSaveDataVersion4::Chain>>,
        }
        methods {
            inst fn Convert(index: __il::Gc<crate::BeatmapSaveDataVersion4::ChainBeatIndex>) -> __il::Gc<crate::GlobalNamespace::BeatmapObjectData>;
            ctor fn New(colorNotes: __il::Gc<__il::Il2CppArray<crate::BeatmapSaveDataVersion4::ColorNote>>, chains: __il::Gc<__il::Il2CppArray<crate::BeatmapSaveDataVersion4::Chain>>, bpmTimeProcessor: __il::Gc<crate::GlobalNamespace::BpmTimeProcessor>);
            inst fn _ctor(colorNotes: __il::Gc<__il::Il2CppArray<crate::BeatmapSaveDataVersion4::ColorNote>>, chains: __il::Gc<__il::Il2CppArray<crate::BeatmapSaveDataVersion4::Chain>>, bpmTimeProcessor: __il::Gc<crate::GlobalNamespace::BpmTimeProcessor>) = ".ctor";
        }
    }
}
