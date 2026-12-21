use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapDataLoaderVersion4+ColorNoteItemConverter")]
cordl_type! {
    #[il2cpp("BeatmapDataLoaderVersion4", "ColorNoteItemConverter", feature = "BeatmapDataLoaderVersion4+ColorNoteItemConverter")]
    class ColorNoteItemConverter: crate::GlobalNamespace::BeatToTimeConverter {
        fields {
            pub _colorNotes: __il::Gc<__il::Il2CppArray<crate::BeatmapSaveDataVersion4::ColorNote>>,
        }
        methods {
            inst fn Convert(index: __il::Gc<crate::BeatmapSaveDataVersion4::BeatmapBeatIndex>) -> __il::Gc<crate::GlobalNamespace::BeatmapObjectData>;
            ctor fn New(colorNotes: __il::Gc<__il::Il2CppArray<crate::BeatmapSaveDataVersion4::ColorNote>>, bpmTimeProcessor: __il::Gc<crate::GlobalNamespace::BpmTimeProcessor>);
            inst fn _ctor(colorNotes: __il::Gc<__il::Il2CppArray<crate::BeatmapSaveDataVersion4::ColorNote>>, bpmTimeProcessor: __il::Gc<crate::GlobalNamespace::BpmTimeProcessor>) = ".ctor";
        }
    }
}
