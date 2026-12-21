use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_FloatingTransformEffect")]
cordl_type! {
    #[il2cpp("", "FloatingTransformEffect", feature = "FloatingTransformEffect")]
    class FloatingTransformEffect: crate::UnityEngine::MonoBehaviour {
        implements {
            crate::Zenject::ITickable,
        }
        fields {
            pub _random: __il::Gc<crate::GlobalNamespace::IRandom>,
            pub _timeHelper: __il::Gc<crate::GlobalNamespace::TimeHelper>,
            pub _positionMultiplier: crate::UnityEngine::Vector3,
            pub _rotationMultiplier: crate::UnityEngine::Vector3,
            pub _rotationTransform: __il::Gc<crate::UnityEngine::Transform>,
            pub _maxRotationDegrees: f32,
            pub _xAmplitude: crate::UnityEngine::Vector2,
            pub _xFrequency: crate::UnityEngine::Vector2,
            pub _yAmplitude: crate::UnityEngine::Vector2,
            pub _yFrequency: crate::UnityEngine::Vector2,
            pub _zAmplitude: crate::UnityEngine::Vector2,
            pub _zFrequency: crate::UnityEngine::Vector2,
            pub _transform: __il::Gc<crate::UnityEngine::Transform>,
            pub _origin: crate::UnityEngine::Vector3,
            pub _offsetX: f32,
            pub _offsetY: f32,
            pub _offsetZ: f32,
            pub _amplitudeX: f32,
            pub _amplitudeY: f32,
            pub _amplitudeZ: f32,
            pub _frequencyX: f32,
            pub _frequencyY: f32,
            pub _frequencyZ: f32,
            pub _targetRotation: crate::UnityEngine::Quaternion,
        }
        methods {
            inst fn GetPoint(_cordl_time: f32) -> crate::UnityEngine::Vector3;
            ctor fn New();
            inst fn Refresh();
            inst fn Start();
            inst fn Tick();
            inst fn _ctor() = ".ctor";
        }
    }
}
