use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Rotate")]
cordl_type! {
    #[il2cpp("", "Rotate", feature = "Rotate")]
    class Rotate: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _rotationVector: crate::UnityEngine::Vector3,
            pub _speed: f32,
            pub _randomize: bool,
            pub _randomMinMultiplier: crate::UnityEngine::Vector3,
            pub _randomMaxMultiplier: crate::UnityEngine::Vector3,
            pub _transform: __il::Gc<crate::UnityEngine::Transform>,
            pub _startRotationAngles: crate::UnityEngine::Vector3,
            pub _randomizedMultiplier: crate::UnityEngine::Vector3,
        }
        methods {
            inst fn Awake();
            ctor fn New();
            inst fn OnBecameInvisible();
            inst fn OnBecameVisible();
            inst fn Randomize();
            inst fn Update();
            inst fn _ctor() = ".ctor";
        }
    }
}
