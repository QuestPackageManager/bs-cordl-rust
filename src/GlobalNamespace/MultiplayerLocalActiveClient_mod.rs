use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplayerLocalActiveClient")]
cordl_type! {
    #[il2cpp("", "MultiplayerLocalActiveClient", feature = "MultiplayerLocalActiveClient")]
    class MultiplayerLocalActiveClient: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _playerTransforms: __il::Gc<crate::GlobalNamespace::PlayerTransforms>,
            pub _audioTimeSyncController: __il::Gc<crate::GlobalNamespace::AudioTimeSyncController>,
            pub _scoreSyncStateManager: __il::Gc<crate::GlobalNamespace::IScoreSyncStateManager>,
            pub _nodePoseSyncStateManager: __il::Gc<crate::GlobalNamespace::INodePoseSyncStateManager>,
            pub _rpcManager: __il::Gc<crate::GlobalNamespace::IGameplayRpcManager>,
            pub _beatmapObjectManager: __il::Gc<crate::GlobalNamespace::BeatmapObjectManager>,
            pub _scoreController: __il::Gc<crate::GlobalNamespace::IScoreController>,
            pub _comboController: __il::Gc<crate::GlobalNamespace::ComboController>,
        }
        methods {
            inst fn HandleComboDidChange(combo: i32);
            inst fn HandleMultiplierDidChange(multiplier: i32, multiplierProgress: f32);
            inst fn HandleNoteWasAdded(noteData: __il::Gc<crate::GlobalNamespace::NoteData>, noteSpawnData: crate::GlobalNamespace::NoteSpawnData);
            inst fn HandleNoteWasCut(noteController: __il::Gc<crate::GlobalNamespace::NoteController>, noteCutInfo: __il::ByRef<crate::GlobalNamespace::NoteCutInfo>);
            inst fn HandleNoteWasMissed(noteController: __il::Gc<crate::GlobalNamespace::NoteController>);
            inst fn HandleObstacleWasAdded(obstacleData: __il::Gc<crate::GlobalNamespace::ObstacleData>, obstacleSpawnData: crate::GlobalNamespace::ObstacleSpawnData, rotation: f32);
            inst fn HandleScoreDidChange(multipliedScore: i32, modifiedScore: i32);
            inst fn HandleSliderWasAdded(sliderData: __il::Gc<crate::GlobalNamespace::SliderData>, sliderSpawnData: crate::GlobalNamespace::SliderSpawnData);
            inst fn LateUpdate();
            ctor fn New();
            inst fn OnDestroy();
            inst fn Start();
            inst fn _ctor() = ".ctor";
        }
    }
}
