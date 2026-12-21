use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapDataLoaderVersion4+ArcItemConverter")]
cordl_type! {
    #[il2cpp("BeatmapDataLoaderVersion4", "ArcItemConverter", feature = "BeatmapDataLoaderVersion4+ArcItemConverter")]
    class ArcItemConverter: crate::GlobalNamespace::BeatToTimeConverter {
        fields {
            pub _colorNotes: __il::Gc<__il::Il2CppArray<crate::BeatmapSaveDataVersion4::ColorNote>>,
            pub _arcs: __il::Gc<__il::Il2CppArray<crate::BeatmapSaveDataVersion4::Arc>>,
        }
        methods {
            inst fn Convert(index: __il::Gc<crate::BeatmapSaveDataVersion4::ArcBeatIndex>) -> __il::Gc<crate::GlobalNamespace::BeatmapObjectData>;
            ctor fn New(colorNotes: __il::Gc<__il::Il2CppArray<crate::BeatmapSaveDataVersion4::ColorNote>>, arcs: __il::Gc<__il::Il2CppArray<crate::BeatmapSaveDataVersion4::Arc>>, bpmTimeProcessor: __il::Gc<crate::GlobalNamespace::BpmTimeProcessor>);
            inst fn _ctor(colorNotes: __il::Gc<__il::Il2CppArray<crate::BeatmapSaveDataVersion4::ColorNote>>, arcs: __il::Gc<__il::Il2CppArray<crate::BeatmapSaveDataVersion4::Arc>>, bpmTimeProcessor: __il::Gc<crate::GlobalNamespace::BpmTimeProcessor>) = ".ctor";
        }
    }
}
