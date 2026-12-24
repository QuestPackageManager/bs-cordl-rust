use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_RandomizedPitch")]
cordl_type! {
    #[il2cpp("", "RandomizedPitch", feature = "RandomizedPitch")]
    class RandomizedPitch: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _audioSource: __il::Gc<crate::UnityEngine::AudioSource>,
            pub _minPitchMultiplier: f32,
            pub _maxPitchMultiplier: f32,
            pub _playOnAwake: bool,
            pub _originalPitch: f32,
            pub _restoringCoroutine: __il::Gc<crate::UnityEngine::Coroutine>,
        }
        methods {
            ctor fn New();
            inst fn OnEnable();
            inst fn Play();
            inst fn PlayDelayed(delay: f32);
            inst fn PlayDelayedCoroutine(delay: f32) -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn RestorePitchWithDelay(delay: f32) -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn _ctor() = ".ctor";
        }
    }
}
