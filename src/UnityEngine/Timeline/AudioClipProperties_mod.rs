use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Timeline+AudioClipProperties")]
cordl_type! {
    #[il2cpp("UnityEngine.Timeline", "AudioClipProperties", feature = "UnityEngine+Timeline+AudioClipProperties")]
    class AudioClipProperties: crate::UnityEngine::Playables::PlayableBehaviour {
        fields {
            pub volume: f32,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
