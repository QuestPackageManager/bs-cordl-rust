use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapDataLoaderVersion4+NjsEventConverter")]
cordl_type! {
    #[il2cpp("BeatmapDataLoaderVersion4", "NjsEventConverter", feature = "BeatmapDataLoaderVersion4+NjsEventConverter")]
    class NjsEventConverter: crate::GlobalNamespace::BeatToTimeConverter {
        fields {
            pub _noteJumpMovementSpeedEvents: __il::Gc<__il::Il2CppArray<crate::BeatmapSaveDataVersion4::NoteJumpMovementSpeedEvent>>,
        }
        methods {
            inst fn Convert(index: __il::Gc<crate::BeatmapSaveDataVersion4::BeatIndex>) -> __il::Gc<crate::GlobalNamespace::NoteJumpSpeedEventData>;
            ctor fn New(noteJumpMovementSpeedEvents: __il::Gc<__il::Il2CppArray<crate::BeatmapSaveDataVersion4::NoteJumpMovementSpeedEvent>>, bpmTimeProcessor: __il::Gc<crate::GlobalNamespace::IBeatToTimeConverter>);
            inst fn _ctor(noteJumpMovementSpeedEvents: __il::Gc<__il::Il2CppArray<crate::BeatmapSaveDataVersion4::NoteJumpMovementSpeedEvent>>, bpmTimeProcessor: __il::Gc<crate::GlobalNamespace::IBeatToTimeConverter>) = ".ctor";
        }
    }
}
