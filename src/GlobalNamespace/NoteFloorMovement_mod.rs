use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_NoteFloorMovement")]
cordl_type! {
    #[il2cpp("", "NoteFloorMovement", feature = "NoteFloorMovement")]
    class NoteFloorMovement: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _rotatedObject: __il::Gc<crate::UnityEngine::Transform>,
            pub _playerTransforms: __il::Gc<crate::GlobalNamespace::PlayerTransforms>,
            pub _audioTimeSyncController: __il::Gc<crate::GlobalNamespace::IAudioTimeSource>,
            pub _variableMovementDataProvider: __il::Gc<crate::GlobalNamespace::IVariableMovementDataProvider>,
            pub _localPosition: crate::UnityEngine::Vector3,
            pub _beatTime: f32,
            pub _moveStartOffset: crate::UnityEngine::Vector3,
            pub _moveEndOffset: crate::UnityEngine::Vector3,
            pub _worldRotation: crate::UnityEngine::Quaternion,
            pub _inverseWorldRotation: crate::UnityEngine::Quaternion,
        }
        methods {
            inst fn Init(worldRotation: f32, beatTime: f32, moveStartOffset: crate::UnityEngine::Vector3, moveEndOffset: crate::UnityEngine::Vector3);
            inst fn ManualUpdate() -> crate::UnityEngine::Vector3;
            ctor fn New();
            inst fn SetToStart() -> crate::UnityEngine::Vector3;
            inst fn ShouldMove() -> bool;
            inst fn _ctor() = ".ctor";
            inst fn get_distanceToPlayer() -> f32;
            inst fn get_endPos() -> crate::UnityEngine::Vector3;
            inst fn get_inverseWorldRotation() -> crate::UnityEngine::Quaternion;
            inst fn get_localPosition() -> crate::UnityEngine::Vector3;
            inst fn get_noteTime() -> f32;
            inst fn get_worldRotation() -> crate::UnityEngine::Quaternion;
        }
    }
}
