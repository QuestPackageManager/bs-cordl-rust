use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapObjectSpawnControllerHelpers")]
cordl_type! {
    #[il2cpp("", "BeatmapObjectSpawnControllerHelpers", feature = "BeatmapObjectSpawnControllerHelpers")]
    class BeatmapObjectSpawnControllerHelpers: __il::Il2CppObject {
        methods {
            static fn GetNoteJumpValues(playerSpecificSettings: __il::Gc<crate::GlobalNamespace::PlayerSpecificSettings>, defaultNoteJumpStartBeatOffset: f32, noteJumpValueType: __il::ByRefMut<crate::GlobalNamespace::BeatmapObjectSpawnMovementData_NoteJumpValueType>, noteJumpValue: __il::ByRefMut<f32>);
        }
    }
}
