use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PhysicsPositionsMovementEventEffect")]
cordl_type! {
    #[il2cpp("", "PhysicsPositionsMovementEventEffect", feature = "PhysicsPositionsMovementEventEffect")]
    class PhysicsPositionsMovementEventEffect: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _event: crate::GlobalNamespace::BasicBeatmapEventType,
            pub _movementVector: crate::UnityEngine::Vector3,
            pub _stepSize: f32,
            pub _elasticity: f32,
            pub _friction: f32,
            pub _minMaxSpeed: f32,
            pub _maxMaxSpeed: f32,
            pub _maxAcceleration: f32,
            pub _beatmapCallbacksController: __il::Gc<crate::GlobalNamespace::BeatmapCallbacksController>,
            pub _songTimeFixedUpdateController: __il::Gc<crate::GlobalNamespace::SongTimeFixedUpdateController>,
            pub _transform: __il::Gc<crate::UnityEngine::Transform>,
            pub _startPos: crate::UnityEngine::Vector3,
            pub _velocity: crate::UnityEngine::Vector3,
            pub _prevPosition: crate::UnityEngine::Vector3,
            pub _position: crate::UnityEngine::Vector3,
            pub _targetPosition: crate::UnityEngine::Vector3,
            pub _maxSpeed: f32,
            pub _sqrMaxSpeed: f32,
            pub _beatmapDataCallbackWrapper: __il::Gc<crate::GlobalNamespace::BeatmapDataCallbackWrapper>,
        }
        methods {
            inst fn HandleBeatmapEvent(basicBeatmapEventData: __il::Gc<crate::GlobalNamespace::BasicBeatmapEventData>);
            inst fn HandleSongTimeFixedUpdate(fixedDeltaTime: f32);
            inst fn HandleSongTimeUpdate();
            ctor fn New();
            inst fn OnDestroy();
            inst fn Start();
            inst fn _ctor() = ".ctor";
        }
    }
}
