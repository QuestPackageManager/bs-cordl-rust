use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_WaypointsTestGameplayManager")]
cordl_type! {
    #[il2cpp("", "WaypointsTestGameplayManager", feature = "WaypointsTestGameplayManager")]
    class WaypointsTestGameplayManager: crate::UnityEngine::MonoBehaviour {
        fields {
            pub _outerCapsuleStart: crate::UnityEngine::Vector3,
            pub _outerCapsuleEnd: crate::UnityEngine::Vector3,
            pub _outerCapsuleRadius: f32,
            pub _innerSphereOffset: crate::UnityEngine::Vector3,
            pub _innerSphereRadius: f32,
            pub _layersToColliderWith: crate::UnityEngine::LayerMask,
            pub _characterSpawnController: __il::Gc<crate::GlobalNamespace::BTSCharacterSpawnController>,
            pub _audioTimeSource: __il::Gc<crate::GlobalNamespace::IAudioTimeSource>,
            pub _standardSceneSetupData: __il::Gc<crate::GlobalNamespace::StandardGameplaySceneSetupData>,
            pub _levelSceneSetupData: __il::Gc<crate::GlobalNamespace::GameplayCoreSceneSetupData>,
            pub _target: __il::Gc<crate::UnityEngine::Transform>,
            pub _firstPosSaved: bool,
            pub _speedSaved: bool,
            pub _lastFramePos: crate::UnityEngine::Vector3,
            pub _lastFrameSpeed: f32,
            pub _biggestFrameSpeed: f32,
            pub _biggestFrameSpeedSongTime: f32,
            pub _biggestAcceleration: f32,
            pub _biggestAccelerationSongTime: f32,
        }
        methods {
            inst fn GetBar(songTime: f32) -> __il::Gc<__il::Il2CppString>;
            inst fn LateUpdate();
            ctor fn New();
            inst fn OnDestroy();
            inst fn OnDrawGizmos();
            inst fn Start();
            inst fn _ctor() = ".ctor";
        }
    }
}
