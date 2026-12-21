use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+VFX+VisualEffectControlTrackMixerBehaviour")]
cordl_type! {
    #[il2cpp("UnityEngine.VFX", "VisualEffectControlTrackMixerBehaviour", feature = "UnityEngine+VFX+VisualEffectControlTrackMixerBehaviour")]
    class VisualEffectControlTrackMixerBehaviour: crate::UnityEngine::Playables::PlayableBehaviour {
        fields {
            pub m_ScrubbingCacheHelper: __il::Gc<crate::UnityEngine::VFX::VisualEffectControlTrackController>,
            pub m_Target: __il::Gc<crate::UnityEngine::VFX::VisualEffect>,
            pub m_ReinitWithBinding: bool,
            pub m_ReinitWithUnbinding: bool,
        }
        methods {
            inst fn ApplyFrame(playable: crate::UnityEngine::Playables::Playable, data: crate::UnityEngine::Playables::FrameData);
            inst fn BindVFX(vfx: __il::Gc<crate::UnityEngine::VFX::VisualEffect>);
            inst fn Init(parentTrack: __il::Gc<crate::UnityEngine::VFX::VisualEffectControlTrack>, reinitWithBinding: bool, reinitWithUnbinding: bool);
            inst fn InvalidateScrubbingHelper();
            ctor fn New();
            virtual(18) fn OnBehaviourPause(playable: crate::UnityEngine::Playables::Playable, data: crate::UnityEngine::Playables::FrameData);
            virtual(15) fn OnPlayableCreate(playable: crate::UnityEngine::Playables::Playable);
            virtual(16) fn OnPlayableDestroy(playable: crate::UnityEngine::Playables::Playable);
            virtual(19) fn PrepareFrame(playable: crate::UnityEngine::Playables::Playable, data: crate::UnityEngine::Playables::FrameData);
            inst fn UnbindVFX();
            inst fn _ctor() = ".ctor";
        }
    }
}
