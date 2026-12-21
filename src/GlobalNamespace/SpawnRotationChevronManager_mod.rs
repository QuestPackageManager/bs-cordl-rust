use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SpawnRotationChevronManager")]
cordl_type! {
    #[il2cpp("", "SpawnRotationChevronManager", feature = "SpawnRotationChevronManager")]
    class SpawnRotationChevronManager: crate::UnityEngine::MonoBehaviour {
        fields {
            pub _fadeInTime: f32,
            pub _fadeOutTime: f32,
            pub _jumpStartOffsetTime: f32,
            pub _cutOffsetTime: f32,
            pub _fadeInLightAmountCurve: __il::Gc<crate::UnityEngine::AnimationCurve>,
            pub _fadeOutLightAmountCurve: __il::Gc<crate::UnityEngine::AnimationCurve>,
            pub _chevronPool: __il::Gc<crate::GlobalNamespace::SpawnRotationChevron_Pool>,
            pub _audioTimeSyncController: __il::Gc<crate::GlobalNamespace::IAudioTimeSource>,
            pub _beatmapObjectSpawnController: __il::Gc<crate::GlobalNamespace::BeatmapObjectSpawnController>,
            pub _beatmapCallbacksController: __il::Gc<crate::GlobalNamespace::BeatmapCallbacksController>,
            pub _variableMovementDataProvider: __il::Gc<crate::GlobalNamespace::IVariableMovementDataProvider>,
            pub _spawnRotationDataCallbackWrapper: __il::Gc<crate::GlobalNamespace::BeatmapDataCallbackWrapper>,
            pub _beatmapObjectDataCallbackWrapper: __il::Gc<crate::GlobalNamespace::BeatmapDataCallbackWrapper>,
            pub _directionToDataDictionary: __il::Gc<crate::System::Collections::Generic::Dictionary_2<i32, __il::Gc<crate::GlobalNamespace::SpawnRotationChevronManager_DirectionData>>>,
            pub _activeDirections: __il::Gc<crate::System::Collections::Generic::HashSet_1<i32>>,
            pub _reusableDirectionsList: __il::Gc<crate::System::Collections::Generic::List_1<i32>>,
            pub _queuedDirectionData: __il::Gc<crate::System::Collections::Generic::Queue_1<crate::GlobalNamespace::SpawnRotationChevronManager_QueuedDirectionData>>,
            pub _currentSpawnRotation: f32,
        }
        types {
            #[cfg(feature = "SpawnRotationChevronManager+DirectionData")]
            pub DirectionData = crate::GlobalNamespace::SpawnRotationChevronManager_DirectionData;
            #[cfg(feature = "SpawnRotationChevronManager+QueuedDirectionData")]
            pub QueuedDirectionData = crate::GlobalNamespace::SpawnRotationChevronManager_QueuedDirectionData;
        }
        methods {
            inst fn HandleBeatmapObjectCallback(beatmapObjectData: __il::Gc<crate::GlobalNamespace::BeatmapObjectData>);
            inst fn HandleBeatmapObjectSpawnControllerDidInit();
            ctor fn New();
            inst fn OnDestroy();
            inst fn SpawnDirectionData(_cordl_time: f32, duration: f32, rotation: i32);
            inst fn Start();
            inst fn Update();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_SpawnRotationChevronManager+DirectionData")]
cordl_type! {
    #[il2cpp("", "SpawnRotationChevronManager/DirectionData", feature = "SpawnRotationChevronManager+DirectionData")]
    class SpawnRotationChevronManager_DirectionData: __il::Il2CppObject {
        fields {
            pub chevron: __il::Gc<crate::GlobalNamespace::SpawnRotationChevron>,
            pub fullyLit: bool,
            pub fadeOutStartTime: f32,
            pub fadeInEndTime: f32,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_SpawnRotationChevronManager+QueuedDirectionData")]
cordl_type! {
    #[il2cpp("", "SpawnRotationChevronManager/QueuedDirectionData", feature = "SpawnRotationChevronManager+QueuedDirectionData")]
    struct SpawnRotationChevronManager_QueuedDirectionData {
        fields {
            pub _cordl_time: f32,
            pub duration: f32,
            pub rotation: i32,
        }
        methods {
            inst fn _ctor(_cordl_time: f32, duration: f32, rotation: i32) = ".ctor";
        }
    }
}
