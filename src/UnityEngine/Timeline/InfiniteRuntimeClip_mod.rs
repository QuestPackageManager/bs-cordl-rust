use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Timeline+InfiniteRuntimeClip")]
cordl_type! {
    #[il2cpp("UnityEngine.Timeline", "InfiniteRuntimeClip", feature = "UnityEngine+Timeline+InfiniteRuntimeClip")]
    class InfiniteRuntimeClip: crate::UnityEngine::Timeline::RuntimeElement {
        fields {
            pub m_Playable: crate::UnityEngine::Playables::Playable,
        }
        methods {
            virtual(10) fn DisableAt(localTime: f64, rootDuration: f64, frameData: crate::UnityEngine::Playables::FrameData);
            virtual(9) fn EvaluateAt(localTime: f64, frameData: crate::UnityEngine::Playables::FrameData);
            ctor fn New(playable: crate::UnityEngine::Playables::Playable);
            inst fn _ctor(playable: crate::UnityEngine::Playables::Playable) = ".ctor";
            virtual(7) fn get_intervalEnd() -> i64;
            virtual(6) fn get_intervalStart() -> i64;
            virtual(8) fn set_enable(value: bool);
        }
    }
}
