use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+VFX+VisualEffectControlTrack")]
cordl_type! {
    #[il2cpp("UnityEngine.VFX", "VisualEffectControlTrack", feature = "UnityEngine+VFX+VisualEffectControlTrack")]
    class VisualEffectControlTrack: crate::UnityEngine::Timeline::TrackAsset, marker = UnityObject {
        fields {
            pub m_VFXVersion: i32,
            pub reinit: crate::UnityEngine::VFX::VisualEffectControlTrack_ReinitMode,
        }
        consts {
            kCurrentVersion: i32 = 1i32;
        }
        types {
            #[cfg(feature = "UnityEngine+VFX+VisualEffectControlTrack+ReinitMode")]
            pub ReinitMode = crate::UnityEngine::VFX::VisualEffectControlTrack_ReinitMode;
        }
        methods {
            virtual(24) fn CreateTrackMixer(graph: crate::UnityEngine::Playables::PlayableGraph, go: __il::Gc<crate::UnityEngine::GameObject>, inputCount: i32) -> crate::UnityEngine::Playables::Playable;
            virtual(29) fn GatherProperties(director: __il::Gc<crate::UnityEngine::Playables::PlayableDirector>, driver: __il::Gc<crate::UnityEngine::Timeline::IPropertyCollector>);
            inst fn IsUpToDate() -> bool;
            ctor fn New();
            virtual(20) fn OnBeforeTrackSerialize();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+VFX+VisualEffectControlTrack+ReinitMode")]
cordl_type! {
    #[il2cpp("UnityEngine.VFX", "VisualEffectControlTrack/ReinitMode")]
    enum VisualEffectControlTrack_ReinitMode: i32 {
        None = 0i32,
        OnBindingDisable = 2i32,
        OnBindingEnable = 1i32,
        OnBindingEnableOrDisable = 3i32,
    }
}
