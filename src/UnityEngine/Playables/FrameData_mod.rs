use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Playables+FrameData")]
cordl_type! {
    #[il2cpp("UnityEngine.Playables", "FrameData", feature = "UnityEngine+Playables+FrameData")]
    struct FrameData {
        fields {
            pub m_FrameID: u64,
            pub m_DeltaTime: f64,
            pub m_Weight: f32,
            pub m_EffectiveWeight: f32,
            pub m_EffectiveParentDelay: f64,
            pub m_EffectiveParentSpeed: f32,
            pub m_EffectiveSpeed: f32,
            pub m_Flags: crate::UnityEngine::Playables::FrameData_Flags,
            pub m_Output: crate::UnityEngine::Playables::PlayableOutput,
        }
        types {
            #[cfg(feature = "UnityEngine+Playables+FrameData+EvaluationType")]
            pub EvaluationType = crate::UnityEngine::Playables::FrameData_EvaluationType;
            #[cfg(feature = "UnityEngine+Playables+FrameData+Flags")]
            pub Flags = crate::UnityEngine::Playables::FrameData_Flags;
        }
        methods {
            inst fn HasFlags(flag: crate::UnityEngine::Playables::FrameData_Flags) -> bool;
            inst fn get_deltaTime() -> f32;
            inst fn get_effectivePlayState() -> crate::UnityEngine::Playables::PlayState;
            inst fn get_effectiveSpeed() -> f32;
            inst fn get_evaluationType() -> crate::UnityEngine::Playables::FrameData_EvaluationType;
            inst fn get_output() -> crate::UnityEngine::Playables::PlayableOutput;
            inst fn get_seekOccurred() -> bool;
            inst fn get_timeHeld() -> bool;
            inst fn get_timeLooped() -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Playables+FrameData+EvaluationType")]
cordl_type! {
    #[il2cpp("UnityEngine.Playables", "FrameData/EvaluationType")]
    enum FrameData_EvaluationType: i32 {
        Evaluate = 0i32,
        Playback = 1i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Playables+FrameData+Flags")]
cordl_type! {
    #[il2cpp("UnityEngine.Playables", "FrameData/Flags")]
    enum FrameData_Flags: i32 {
        EffectivePlayStateDelayed = 16i32,
        EffectivePlayStatePlaying = 32i32,
        Evaluate = 1i32,
        Hold = 8i32,
        Loop = 4i32,
        SeekOccured = 2i32,
    }
}
