use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Timeline+AudioMixerProperties")]
cordl_type! {
    #[il2cpp("UnityEngine.Timeline", "AudioMixerProperties", feature = "UnityEngine+Timeline+AudioMixerProperties")]
    class AudioMixerProperties: crate::UnityEngine::Playables::PlayableBehaviour {
        fields {
            pub volume: f32,
            pub stereoPan: f32,
            pub spatialBlend: f32,
        }
        methods {
            ctor fn New();
            virtual(19) fn PrepareFrame(playable: crate::UnityEngine::Playables::Playable, info: crate::UnityEngine::Playables::FrameData);
            inst fn _ctor() = ".ctor";
        }
    }
}
