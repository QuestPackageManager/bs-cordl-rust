use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapObjectSpawnMovementData")]
cordl_type! {
    #[il2cpp("", "BeatmapObjectSpawnMovementData", feature = "BeatmapObjectSpawnMovementData")]
    class BeatmapObjectSpawnMovementData: __il::Il2CppObject {
        fields {
            pub _centerPos: crate::UnityEngine::Vector3,
            pub _maxHalfJumpDistance: f32,
            pub _startHalfJumpDurationInBeats: f32,
            pub _baseLinesHighestJumpPosY: f32,
            pub _upperLinesHighestJumpPosY: f32,
            pub _topLinesHighestJumpPosY: f32,
            pub _verticalObstaclePosY: f32,
            pub _obstacleTopPosY: f32,
            pub _noteLinesCount: i32,
            pub _jumpOffsetYProvider: __il::Gc<crate::GlobalNamespace::IJumpOffsetYProvider>,
            pub _rightVec: crate::UnityEngine::Vector3,
        }
        consts {
            kDefaultMaxHalfJumpDistance: f32 = 18f32;
            kDefaultStartHalfJumpDurationInBeats: f32 = 4f32;
        }
        types {
            #[cfg(feature = "BeatmapObjectSpawnMovementData+NoteJumpValueType")]
            pub NoteJumpValueType = crate::GlobalNamespace::BeatmapObjectSpawnMovementData_NoteJumpValueType;
        }
        methods {
            inst fn Get2DNoteOffset(noteLineIndex: i32, noteLineLayer: crate::GlobalNamespace::NoteLineLayer) -> crate::UnityEngine::Vector2;
            inst fn GetGravityBase(noteLineLayer: crate::GlobalNamespace::NoteLineLayer, beforeJumpLineLayer: crate::GlobalNamespace::NoteLineLayer) -> f32;
            inst fn GetJumpingNoteSpawnData(noteData: __il::Gc<crate::GlobalNamespace::NoteData>) -> crate::GlobalNamespace::NoteSpawnData;
            inst fn GetNoteOffset(noteLineIndex: i32, noteLineLayer: crate::GlobalNamespace::NoteLineLayer) -> crate::UnityEngine::Vector3;
            inst fn GetObstacleOffset(noteLineIndex: i32, noteLineLayer: crate::GlobalNamespace::NoteLineLayer) -> crate::UnityEngine::Vector3;
            inst fn GetObstacleSpawnData(obstacleData: __il::Gc<crate::GlobalNamespace::ObstacleData>) -> crate::GlobalNamespace::ObstacleSpawnData;
            inst fn GetSliderSpawnData(sliderData: __il::Gc<crate::GlobalNamespace::SliderData>) -> crate::GlobalNamespace::SliderSpawnData;
            inst fn HighestJumpPosYForLineLayer(lineLayer: crate::GlobalNamespace::NoteLineLayer) -> f32;
            inst fn HighestJumpPosYForLineLayerWithoutJumpOffset(lineLayer: crate::GlobalNamespace::NoteLineLayer) -> f32;
            inst fn Init(noteLinesCount: i32, jumpOffsetYProvider: __il::Gc<crate::GlobalNamespace::IJumpOffsetYProvider>, rightVec: crate::UnityEngine::Vector3);
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_centerPos() -> crate::UnityEngine::Vector3;
            inst fn get_maxHalfJumpDistance() -> f32;
            inst fn get_noteLinesCount() -> i32;
            inst fn get_noteLinesDistance() -> f32;
            inst fn get_startHalfJumpDurationInBeats() -> f32;
            inst fn get_verticalLayersDistance() -> f32;
        }
    }
}
#[cfg(feature = "cordl_class_BeatmapObjectSpawnMovementData+NoteJumpValueType")]
cordl_type! {
    #[il2cpp("", "BeatmapObjectSpawnMovementData/NoteJumpValueType")]
    enum BeatmapObjectSpawnMovementData_NoteJumpValueType: i32 {
        BeatOffset = 1i32,
        JumpDuration = 2i32,
    }
}
