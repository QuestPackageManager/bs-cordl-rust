use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SaberSound")]
cordl_type! {
    #[il2cpp("", "SaberSound", feature = "SaberSound")]
    class SaberSound: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _saberTop: __il::Gc<crate::UnityEngine::Transform>,
            pub _audioSource: __il::Gc<crate::UnityEngine::AudioSource>,
            pub _pitchBySpeedCurve: __il::Gc<crate::UnityEngine::AnimationCurve>,
            pub _gainBySpeedCurve: __il::Gc<crate::UnityEngine::AnimationCurve>,
            pub _speedMultiplier: f32,
            pub _upSmooth: f32,
            pub _downSmooth: f32,
            pub _noSoundTopThresholdSqr: f32,
            pub _prevPos: crate::UnityEngine::Vector3,
            pub _speed: f32,
        }
        methods {
            ctor fn New();
            inst fn Start();
            inst fn Update();
            inst fn _ctor() = ".ctor";
        }
    }
}
