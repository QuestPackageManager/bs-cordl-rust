use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Timeline+RuntimeClip")]
cordl_type! {
    #[il2cpp("UnityEngine.Timeline", "RuntimeClip", feature = "UnityEngine+Timeline+RuntimeClip")]
    class RuntimeClip: crate::UnityEngine::Timeline::RuntimeClipBase {
        fields {
            pub m_Clip: __il::Gc<crate::UnityEngine::Timeline::TimelineClip>,
            pub m_Playable: crate::UnityEngine::Playables::Playable,
            pub m_ParentMixer: crate::UnityEngine::Playables::Playable,
        }
        methods {
            inst fn Create(clip: __il::Gc<crate::UnityEngine::Timeline::TimelineClip>, clipPlayable: crate::UnityEngine::Playables::Playable, parentMixer: crate::UnityEngine::Playables::Playable);
            virtual(10) fn DisableAt(localTime: f64, rootDuration: f64, frameData: crate::UnityEngine::Playables::FrameData);
            virtual(9) fn EvaluateAt(localTime: f64, frameData: crate::UnityEngine::Playables::FrameData);
            ctor fn New(clip: __il::Gc<crate::UnityEngine::Timeline::TimelineClip>, clipPlayable: crate::UnityEngine::Playables::Playable, parentMixer: crate::UnityEngine::Playables::Playable);
            inst fn SetDuration(duration: f64);
            inst fn SetTime(_cordl_time: f64);
            inst fn _ctor(clip: __il::Gc<crate::UnityEngine::Timeline::TimelineClip>, clipPlayable: crate::UnityEngine::Playables::Playable, parentMixer: crate::UnityEngine::Playables::Playable) = ".ctor";
            inst fn get_clip() -> __il::Gc<crate::UnityEngine::Timeline::TimelineClip>;
            virtual(12) fn get_duration() -> f64;
            inst fn get_mixer() -> crate::UnityEngine::Playables::Playable;
            inst fn get_playable() -> crate::UnityEngine::Playables::Playable;
            virtual(11) fn get_start() -> f64;
            virtual(8) fn set_enable(value: bool);
        }
    }
}
