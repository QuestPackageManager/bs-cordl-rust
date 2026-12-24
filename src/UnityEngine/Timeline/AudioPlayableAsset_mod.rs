use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Timeline+AudioPlayableAsset")]
cordl_type! {
    #[il2cpp("UnityEngine.Timeline", "AudioPlayableAsset", feature = "UnityEngine+Timeline+AudioPlayableAsset")]
    class AudioPlayableAsset: crate::UnityEngine::Playables::PlayableAsset, marker = UnityObject {
        implements {
            crate::UnityEngine::Timeline::ITimelineClipAsset,
        }
        fields {
            pub m_Clip: __il::Gc<crate::UnityEngine::AudioClip>,
            pub m_Loop: bool,
            pub m_bufferingTime: f32,
            pub m_ClipProperties: __il::Gc<crate::UnityEngine::Timeline::AudioClipProperties>,
        }
        methods {
            virtual(6) fn CreatePlayable(graph: crate::UnityEngine::Playables::PlayableGraph, go: __il::Gc<crate::UnityEngine::GameObject>) -> crate::UnityEngine::Playables::Playable;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_bufferingTime() -> f32;
            inst fn get_clip() -> __il::Gc<crate::UnityEngine::AudioClip>;
            inst fn get_clipCaps() -> crate::UnityEngine::Timeline::ClipCaps;
            virtual(7) fn get_duration() -> f64;
            inst fn get_loop() -> bool;
            virtual(8) fn get_outputs() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::UnityEngine::Playables::PlayableBinding>>;
            inst fn set_bufferingTime(value: f32);
            inst fn set_clip(value: __il::Gc<crate::UnityEngine::AudioClip>);
            inst fn set_loop(value: bool);
        }
    }
}
