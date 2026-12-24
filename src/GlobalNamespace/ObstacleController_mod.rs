use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ObstacleController")]
cordl_type! {
    #[il2cpp("", "ObstacleController", feature = "ObstacleController")]
    class ObstacleController: crate::GlobalNamespace::ObstacleControllerBase, marker = UnityObject {
        implements {
            crate::GlobalNamespace::IBeatmapObjectController,
        }
        fields {
            pub _layerSwitch: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::GameObject>>>,
            pub _stretchableObstacle: __il::Gc<crate::GlobalNamespace::StretchableObstacle>,
            pub _endDistanceOffset: f32,
            pub _visualWrappers: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::GameObject>>>,
            pub _obstacleMaterialSetter: __il::Gc<crate::GlobalNamespace::ObstacleMaterialSetter>,
            pub _audioTimeSyncController: __il::Gc<crate::GlobalNamespace::IAudioTimeSource>,
            pub _colorManager: __il::Gc<crate::GlobalNamespace::ColorManager>,
            pub finishedMovementEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::ObstacleController>>>,
            pub passedThreeQuartersOfJumpDurationEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::ObstacleController>>>,
            pub passedAvoidedMarkEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::ObstacleController>>>,
            pub didDissolveEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::ObstacleController>>>,
            pub didUpdateProgress: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::ObstacleController>, f32>>,
            pub _width: f32,
            pub _height: f32,
            pub _length: f32,
            pub _obstacleDuration: f32,
            pub _passedThreeQuartersOfJumpDurationReported: bool,
            pub _passedAvoidedMarkReported: bool,
            pub _bounds: crate::UnityEngine::Bounds,
            pub _dissolving: bool,
            pub _obstacleData: __il::Gc<crate::GlobalNamespace::ObstacleData>,
            pub _obstacleSpawnData: crate::GlobalNamespace::ObstacleSpawnData,
            pub _color: crate::UnityEngine::Color,
            pub _startPos: crate::UnityEngine::Vector3,
            pub _midPos: crate::UnityEngine::Vector3,
            pub _endPos: crate::UnityEngine::Vector3,
            pub _startTimeOffset: f32,
            pub _passedThreeQuartersOfJumpDurationTime: f32,
            pub _passedAvoidedMarkTime: f32,
            pub _finishMovementTime: f32,
            pub _worldRotation: crate::UnityEngine::Quaternion,
        }
        consts {
            kAvoidMarkTimeOffset: f32 = 0.15f32;
        }
        types {
            #[cfg(feature = "ObstacleController+Layers")]
            pub Layers = crate::GlobalNamespace::ObstacleController_Layers;
            #[cfg(feature = "ObstacleController+Pool")]
            pub Pool = crate::GlobalNamespace::ObstacleController_Pool;
        }
        methods {
            inst fn Dissolve(duration: f32);
            inst fn DissolveCoroutine(duration: f32) -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn GetObstacleLength() -> f32;
            inst fn GetPosForTime(_cordl_time: f32) -> crate::UnityEngine::Vector3;
            inst fn Hide(hide: bool);
            virtual(7) fn Init(obstacleData: __il::Gc<crate::GlobalNamespace::ObstacleData>, obstacleSpawnData: __il::ByRef<crate::GlobalNamespace::ObstacleSpawnData>);
            inst fn InitGraphics(settings: crate::BeatSaber::Settings::Settings);
            inst fn ManualUpdate();
            ctor fn New();
            inst fn Pause(pause: bool);
            inst fn Update();
            inst fn _ctor() = ".ctor";
            inst fn add_didDissolveEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::ObstacleController>>>);
            inst fn add_didUpdateProgress(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::ObstacleController>, f32>>);
            inst fn add_finishedMovementEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::ObstacleController>>>);
            inst fn add_passedAvoidedMarkEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::ObstacleController>>>);
            inst fn add_passedThreeQuartersOfJumpDurationEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::ObstacleController>>>);
            inst fn get_bounds() -> crate::UnityEngine::Bounds;
            inst fn get_color() -> crate::UnityEngine::Color;
            inst fn get_hasPassedAvoidedMark() -> bool;
            inst fn get_height() -> f32;
            inst fn get_length() -> f32;
            inst fn get_manualUvOffset() -> f32;
            inst fn get_obstacleData() -> __il::Gc<crate::GlobalNamespace::ObstacleData>;
            inst fn get_width() -> f32;
            inst fn remove_didDissolveEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::ObstacleController>>>);
            inst fn remove_didUpdateProgress(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::ObstacleController>, f32>>);
            inst fn remove_finishedMovementEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::ObstacleController>>>);
            inst fn remove_passedAvoidedMarkEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::ObstacleController>>>);
            inst fn remove_passedThreeQuartersOfJumpDurationEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::ObstacleController>>>);
        }
    }
}
#[cfg(feature = "cordl_class_ObstacleController+Layers")]
cordl_type! {
    #[il2cpp("", "ObstacleController/Layers", feature = "ObstacleController+Layers")]
    class ObstacleController_Layers: __il::Il2CppObject {}
}
#[cfg(feature = "cordl_class_ObstacleController+Pool")]
cordl_type! {
    #[il2cpp("", "ObstacleController/Pool", feature = "ObstacleController+Pool")]
    class ObstacleController_Pool: crate::Zenject::MonoMemoryPool_1<__il::Gc<crate::GlobalNamespace::ObstacleController>> {
        fields {
            pub _settingsManager: __il::Gc<crate::GlobalNamespace::SettingsManager>,
        }
        methods {
            ctor fn New();
            virtual(18) fn OnCreated(item: __il::Gc<crate::GlobalNamespace::ObstacleController>);
            inst fn _ctor() = ".ctor";
        }
    }
}
