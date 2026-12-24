use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IVariableMovementDataProvider")]
cordl_type! {
    #[il2cpp("", "IVariableMovementDataProvider", feature = "IVariableMovementDataProvider")]
    interface IVariableMovementDataProvider, contract = IVariableMovementDataProvider_Methods {
        methods {
            virtual(12) fn CalculateCurrentNoteJumpGravity(gravityBase: f32) -> f32;
            virtual(11) fn Init(startHalfJumpDurationInBeats: f32, maxHalfJumpDistance: f32, noteJumpMovementSpeed: f32, minRelativeNoteJumpSpeed: f32, bpm: f32, noteJumpValueType: crate::GlobalNamespace::BeatmapObjectSpawnMovementData_NoteJumpValueType, noteJumpValue: f32, centerPosition: crate::UnityEngine::Vector3, forwardVector: crate::UnityEngine::Vector3);
            virtual(13) fn JumpPosYForLineLayerAtDistanceFromPlayerWithoutJumpOffset(highestJumpPosY: f32, distanceFromPlayer: f32) -> f32;
            virtual(3) fn get_halfJumpDuration() -> f32;
            virtual(1) fn get_jumpDistance() -> f32;
            virtual(2) fn get_jumpDuration() -> f32;
            virtual(10) fn get_jumpEndPosition() -> crate::UnityEngine::Vector3;
            virtual(4) fn get_moveDuration() -> f32;
            virtual(9) fn get_moveEndPosition() -> crate::UnityEngine::Vector3;
            virtual(8) fn get_moveStartPosition() -> crate::UnityEngine::Vector3;
            virtual(7) fn get_noteJumpSpeed() -> f32;
            virtual(5) fn get_spawnAheadTime() -> f32;
            virtual(6) fn get_waitingDuration() -> f32;
            virtual(0) fn get_wasUpdatedThisFrame() -> bool;
        }
    }
}
