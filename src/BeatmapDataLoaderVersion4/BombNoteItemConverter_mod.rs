use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapDataLoaderVersion4+BombNoteItemConverter")]
cordl_type! {
    #[il2cpp("BeatmapDataLoaderVersion4", "BombNoteItemConverter", feature = "BeatmapDataLoaderVersion4+BombNoteItemConverter")]
    class BombNoteItemConverter: crate::GlobalNamespace::BeatToTimeConverter {
        fields {
            pub _bombNotes: __il::Gc<__il::Il2CppArray<crate::BeatmapSaveDataVersion4::BombNote>>,
        }
        methods {
            inst fn Convert(index: __il::Gc<crate::BeatmapSaveDataVersion4::BeatmapBeatIndex>) -> __il::Gc<crate::GlobalNamespace::BeatmapObjectData>;
            ctor fn New(bombNotes: __il::Gc<__il::Il2CppArray<crate::BeatmapSaveDataVersion4::BombNote>>, bpmTimeProcessor: __il::Gc<crate::GlobalNamespace::BpmTimeProcessor>);
            inst fn _ctor(bombNotes: __il::Gc<__il::Il2CppArray<crate::BeatmapSaveDataVersion4::BombNote>>, bpmTimeProcessor: __il::Gc<crate::GlobalNamespace::BpmTimeProcessor>) = ".ctor";
        }
    }
}
