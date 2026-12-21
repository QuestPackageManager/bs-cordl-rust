use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MockPlayerGamePoseGeneratorAI")]
cordl_type! {
    #[il2cpp("", "MockPlayerGamePoseGeneratorAI", feature = "MockPlayerGamePoseGeneratorAI")]
    class MockPlayerGamePoseGeneratorAI: crate::GlobalNamespace::MockPlayerGamePoseGenerator {
        fields {
            pub _scoreCalculator: __il::Gc<crate::GlobalNamespace::IMockPlayerScoreCalculator>,
            pub _lastKnowScore: i32,
            pub _songStartTime: i64,
            pub _timeScale: f32,
            pub _onSongFinished: __il::Gc<crate::System::Action>,
            pub _gameplayModifiers: __il::Gc<crate::GlobalNamespace::GameplayModifiers>,
            pub _lastEventTime: f32,
            pub _lastHeadPose: crate::UnityEngine::Pose,
            pub _lastLeftHandPose: crate::UnityEngine::Pose,
            pub _lastRightHandPose: crate::UnityEngine::Pose,
            pub _lastSongTime: f32,
            pub _lineCount: i32,
            pub _leftNotes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::MockNoteData>>>,
            pub _rightNotes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::MockNoteData>>>,
            pub _bombNotes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::MockNoteData>>>,
            pub _obstacles: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::MockObstacleData>>>,
            pub _leftNoteIndex: i32,
            pub _rightNoteIndex: i32,
            pub _bombNoteIndex: i32,
            pub _obstacleIndex: i32,
            pub _prevLeftScore: i32,
            pub _prevRightScore: i32,
            pub _nextLeftHitScore: i32,
            pub _nextRightHitScore: i32,
            pub _score: i32,
            pub _combo: i32,
            pub _multiplier: i32,
            pub _fullCombo: bool,
            pub _hasFinishedLevel: bool,
            pub _isInited: bool,
            pub _suppressLevelFinishedRpc_k__BackingField: bool,
        }
        consts {
            kIntroLengthMs: i32 = 10000i32;
        }
        methods {
            static fn Blerp(prevStart: crate::UnityEngine::Vector3, prevEnd: crate::UnityEngine::Vector3, currStart: crate::UnityEngine::Vector3, currEnd: crate::UnityEngine::Vector3, t: f32) -> crate::UnityEngine::Vector3;
            virtual(5) fn Dispose();
            static fn GetCutDirection(cutDirection: crate::GlobalNamespace::NoteCutDirection) -> crate::UnityEngine::Vector3;
            static fn GetNotePosition(lineCount: i32, noteData: __il::Gc<crate::GlobalNamespace::MockNoteData>) -> crate::UnityEngine::Vector3;
            inst fn HandleNoteWasSpawned(userId: __il::Gc<__il::Il2CppString>, syncTime: i64, songTime: f32, noteSpawnInfoNetSerializable: __il::Gc<crate::GlobalNamespace::NoteSpawnInfoNetSerializable>);
            inst fn HandleObstacleWasSpawned(userId: __il::Gc<__il::Il2CppString>, syncTime: i64, songTime: f32, obstacleSpawnInfoNetSerializable: __il::Gc<crate::GlobalNamespace::ObstacleSpawnInfoNetSerializable>);
            inst fn HandleSliderWasSpawned(userId: __il::Gc<__il::Il2CppString>, syncTime: i64, songTime: f32, sliderSpawnInfoNetSerializable: __il::Gc<crate::GlobalNamespace::SliderSpawnInfoNetSerializable>);
            virtual(6) fn Init(introStartTime: i64, beatmapData: __il::Gc<crate::GlobalNamespace::MockBeatmapData>, gameplayModifiers: __il::Gc<crate::GlobalNamespace::GameplayModifiers>, onSongFinished: __il::Gc<crate::System::Action>);
            ctor fn New(multiplayerSessionManager: __il::Gc<crate::GlobalNamespace::IBeatSaberMultiplayerSessionManager>, gameplayRpcManager: __il::Gc<crate::GlobalNamespace::IGameplayRpcManager>, scoreCalculator: __il::Gc<crate::GlobalNamespace::IMockPlayerScoreCalculator>, leftHanded: bool);
            inst fn ProcessNotes(notes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::MockNoteData>>>, handDirection: crate::UnityEngine::Vector3, noteIndex: __il::ByRefMut<i32>, prevHitScore: __il::ByRefMut<i32>, nextHitScore: __il::ByRefMut<i32>, bombs: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::MockNoteData>>>, bombIndex: __il::ByRefMut<i32>, lineCount: i32, songTime: f32, wasHitOrMiss: __il::ByRefMut<bool>) -> crate::UnityEngine::Pose;
            inst fn ProcessObstacles(obstacles: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::MockObstacleData>>>, obstacleIndex: __il::ByRefMut<i32>, lineCount: i32, prevHeadPose: crate::UnityEngine::Pose, leftHandPose: crate::UnityEngine::Pose, rightHandPose: crate::UnityEngine::Pose, songTime: f32) -> crate::UnityEngine::Pose;
            virtual(8) fn SimulateFail();
            virtual(7) fn Tick();
            inst fn UpdateScore(currentScore: __il::ByRefMut<i32>, currentCombo: __il::ByRefMut<i32>, currentMultiplier: __il::ByRefMut<i32>, hitScore: i32, lineCount: i32, lastPose: crate::UnityEngine::Pose, currentPose: crate::UnityEngine::Pose, lastSongTime: f32, songTime: f32, noteData: __il::Gc<crate::GlobalNamespace::MockNoteData>, nextNoteData: __il::Gc<crate::GlobalNamespace::MockNoteData>);
            inst fn _ctor(multiplayerSessionManager: __il::Gc<crate::GlobalNamespace::IBeatSaberMultiplayerSessionManager>, gameplayRpcManager: __il::Gc<crate::GlobalNamespace::IGameplayRpcManager>, scoreCalculator: __il::Gc<crate::GlobalNamespace::IMockPlayerScoreCalculator>, leftHanded: bool) = ".ctor";
            inst fn get_songTime() -> f32;
            inst fn get_suppressLevelFinishedRpc() -> bool;
            inst fn set_suppressLevelFinishedRpc(value: bool);
        }
    }
}
