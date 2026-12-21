use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_StaticBeatmapObjectSpawnMovementData")]
cordl_type! {
    #[il2cpp("", "StaticBeatmapObjectSpawnMovementData", feature = "StaticBeatmapObjectSpawnMovementData")]
    class StaticBeatmapObjectSpawnMovementData: __il::Il2CppObject {
        consts {
            kBaseLinesYPos: f32 = 0.25f32;
            kNoteLinesDistance: f32 = 0.6f32;
            kObstacleVerticalOffset: f32 = -0.15f32;
        }
        methods {
            static fn Get2DNoteOffset(noteLineIndex: i32, noteLinesCount: i32, noteLineLayer: crate::GlobalNamespace::NoteLineLayer) -> crate::UnityEngine::Vector2;
            static fn LineYPosForLineLayer(lineLayer: crate::GlobalNamespace::NoteLineLayer) -> f32;
        }
    }
}
