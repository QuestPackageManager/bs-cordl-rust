use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Timeline+ScheduleRuntimeClip")]
cordl_type! {
    #[il2cpp("UnityEngine.Timeline", "ScheduleRuntimeClip", feature = "UnityEngine+Timeline+ScheduleRuntimeClip")]
    class ScheduleRuntimeClip: crate::UnityEngine::Timeline::RuntimeClipBase {
        fields {
            pub m_Clip: __il::Gc<crate::UnityEngine::Timeline::TimelineClip>,
            pub m_Playable: crate::UnityEngine::Playables::Playable,
            pub m_ParentMixer: crate::UnityEngine::Playables::Playable,
            pub m_StartDelay: f64,
            pub m_FinishTail: f64,
            pub m_Started: bool,
        }
        methods {
            inst fn Create(clip: __il::Gc<crate::UnityEngine::Timeline::TimelineClip>, clipPlayable: crate::UnityEngine::Playables::Playable, parentMixer: crate::UnityEngine::Playables::Playable, startDelay: f64, finishTail: f64);
            virtual(10) fn DisableAt(localTime: f64, rootDuration: f64, frameData: crate::UnityEngine::Playables::FrameData);
            virtual(9) fn EvaluateAt(localTime: f64, frameData: crate::UnityEngine::Playables::FrameData);
            ctor fn New(clip: __il::Gc<crate::UnityEngine::Timeline::TimelineClip>, clipPlayable: crate::UnityEngine::Playables::Playable, parentMixer: crate::UnityEngine::Playables::Playable, startDelay: f64, finishTail: f64);
            inst fn SetTime(_cordl_time: f64);
            inst fn _ctor(clip: __il::Gc<crate::UnityEngine::Timeline::TimelineClip>, clipPlayable: crate::UnityEngine::Playables::Playable, parentMixer: crate::UnityEngine::Playables::Playable, startDelay: f64, finishTail: f64) = ".ctor";
            inst fn get_clip() -> __il::Gc<crate::UnityEngine::Timeline::TimelineClip>;
            virtual(12) fn get_duration() -> f64;
            inst fn get_mixer() -> crate::UnityEngine::Playables::Playable;
            inst fn get_playable() -> crate::UnityEngine::Playables::Playable;
            virtual(11) fn get_start() -> f64;
            virtual(8) fn set_enable(value: bool);
        }
    }
}
