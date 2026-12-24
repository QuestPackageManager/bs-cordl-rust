use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplayerConnectedPlayerBeatmapObjectEventManager")]
cordl_type! {
    #[il2cpp("", "MultiplayerConnectedPlayerBeatmapObjectEventManager", feature = "MultiplayerConnectedPlayerBeatmapObjectEventManager")]
    class MultiplayerConnectedPlayerBeatmapObjectEventManager: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        implements {
            crate::GlobalNamespace::IConnectedPlayerBeatmapObjectEventManager,
        }
        fields {
            pub _connectedPlayer: __il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>,
            pub _gameplayRpcManager: __il::Gc<crate::GlobalNamespace::IGameplayRpcManager>,
            pub _songTimeController: __il::Gc<crate::GlobalNamespace::MultiplayerConnectedPlayerSongTimeSyncController>,
            pub connectedPlayerNoteWasSpawnedEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::NoteSpawnInfoNetSerializable>>>,
            pub connectedPlayerObstacleWasSpawnedEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::ObstacleSpawnInfoNetSerializable>>>,
            pub connectedPlayerSliderWasSpawnedEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::SliderSpawnInfoNetSerializable>>>,
            pub connectedPlayerNoteWasCutEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::NoteCutInfoNetSerializable>>>,
            pub connectedPlayerNoteWasMissedEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::NoteMissInfoNetSerializable>>>,
            pub _beatmapObjectEventQueue: __il::Gc<crate::System::Collections::Generic::Queue_1<crate::GlobalNamespace::MultiplayerConnectedPlayerBeatmapObjectEventManager_TimestampedBeatmapObjectEventData>>,
            pub _paused: bool,
        }
        types {
            #[cfg(feature = "MultiplayerConnectedPlayerBeatmapObjectEventManager+TimestampedBeatmapObjectEventData")]
            pub TimestampedBeatmapObjectEventData = crate::GlobalNamespace::MultiplayerConnectedPlayerBeatmapObjectEventManager_TimestampedBeatmapObjectEventData;
        }
        methods {
            inst fn HandleBeatmapObjectEventData<T>(userId: __il::Gc<__il::Il2CppString>, syncTime: i64, songTime: f32, beatmapObjectEventData: T);
            inst fn InvokeCallback(noteEventData: __il::Gc<crate::GlobalNamespace::IPoolableSerializable>);
            ctor fn New();
            inst fn OnDestroy();
            inst fn Pause();
            inst fn Resume();
            inst fn Start();
            inst fn Update();
            inst fn _ctor() = ".ctor";
            inst fn add_connectedPlayerNoteWasCutEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::NoteCutInfoNetSerializable>>>);
            inst fn add_connectedPlayerNoteWasMissedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::NoteMissInfoNetSerializable>>>);
            inst fn add_connectedPlayerNoteWasSpawnedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::NoteSpawnInfoNetSerializable>>>);
            inst fn add_connectedPlayerObstacleWasSpawnedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::ObstacleSpawnInfoNetSerializable>>>);
            inst fn add_connectedPlayerSliderWasSpawnedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::SliderSpawnInfoNetSerializable>>>);
            inst fn remove_connectedPlayerNoteWasCutEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::NoteCutInfoNetSerializable>>>);
            inst fn remove_connectedPlayerNoteWasMissedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::NoteMissInfoNetSerializable>>>);
            inst fn remove_connectedPlayerNoteWasSpawnedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::NoteSpawnInfoNetSerializable>>>);
            inst fn remove_connectedPlayerObstacleWasSpawnedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::ObstacleSpawnInfoNetSerializable>>>);
            inst fn remove_connectedPlayerSliderWasSpawnedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::SliderSpawnInfoNetSerializable>>>);
        }
    }
}
#[cfg(
    feature = "cordl_class_MultiplayerConnectedPlayerBeatmapObjectEventManager+TimestampedBeatmapObjectEventData"
)]
cordl_type! {
    #[il2cpp("", "MultiplayerConnectedPlayerBeatmapObjectEventManager/TimestampedBeatmapObjectEventData", feature = "MultiplayerConnectedPlayerBeatmapObjectEventManager+TimestampedBeatmapObjectEventData")]
    struct MultiplayerConnectedPlayerBeatmapObjectEventManager_TimestampedBeatmapObjectEventData {
        fields {
            pub _cordl_time: f32,
            pub beatmapObjectEventData: __il::Gc<crate::GlobalNamespace::IPoolableSerializable>,
        }
        methods {
            inst fn _ctor(_cordl_time: f32, beatmapObjectEventData: __il::Gc<crate::GlobalNamespace::IPoolableSerializable>) = ".ctor";
        }
    }
}
