use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PlayerHeightDetector")]
cordl_type! {
    #[il2cpp("", "PlayerHeightDetector", feature = "PlayerHeightDetector")]
    class PlayerHeightDetector: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _playerTransforms: __il::Gc<crate::GlobalNamespace::PlayerTransforms>,
            pub _beatmapCallbacksController: __il::Gc<crate::GlobalNamespace::BeatmapCallbacksController>,
            pub _audioTimeSyncController: __il::Gc<crate::GlobalNamespace::IAudioTimeSource>,
            pub _initData: __il::Gc<crate::GlobalNamespace::PlayerHeightDetector_InitData>,
            pub playerHeightDidChangeEvent: __il::Gc<crate::System::Action_1<f32>>,
            pub _beatmapObjectCallbackWrapper: __il::Gc<crate::GlobalNamespace::BeatmapDataCallbackWrapper>,
            pub _noTopObstaclesStartTime: f32,
            pub _computedPlayerHeight: f32,
            pub _changeWeight: f32,
            pub _lastReportedHeight: f32,
        }
        types {
            #[cfg(feature = "PlayerHeightDetector+InitData")]
            pub InitData = crate::GlobalNamespace::PlayerHeightDetector_InitData;
        }
        methods {
            inst fn BeatmapObjectSpawnCallback(obstacleData: __il::Gc<crate::GlobalNamespace::ObstacleData>);
            inst fn LateUpdate();
            ctor fn New();
            inst fn OnDestroy();
            inst fn Start();
            inst fn _ctor() = ".ctor";
            inst fn add_playerHeightDidChangeEvent(value: __il::Gc<crate::System::Action_1<f32>>);
            inst fn get_playerHeight() -> f32;
            inst fn remove_playerHeightDidChangeEvent(value: __il::Gc<crate::System::Action_1<f32>>);
        }
    }
}
#[cfg(feature = "cordl_class_PlayerHeightDetector+InitData")]
cordl_type! {
    #[il2cpp("", "PlayerHeightDetector/InitData", feature = "PlayerHeightDetector+InitData")]
    class PlayerHeightDetector_InitData: __il::Il2CppObject {
        fields {
            pub headPosToPlayerHeightOffset: f32,
            pub startPlayerHeight: f32,
        }
        methods {
            ctor fn New(headPosToPlayerHeightOffset: f32, startPlayerHeight: f32);
            inst fn _ctor(headPosToPlayerHeightOffset: f32, startPlayerHeight: f32) = ".ctor";
        }
    }
}
