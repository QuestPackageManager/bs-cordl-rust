use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+VFX+VisualEffectControlClip")]
cordl_type! {
    #[il2cpp("UnityEngine.VFX", "VisualEffectControlClip", feature = "UnityEngine+VFX+VisualEffectControlClip")]
    class VisualEffectControlClip: crate::UnityEngine::Playables::PlayableAsset, marker = UnityObject {
        implements {
            crate::UnityEngine::Timeline::ITimelineClipAsset,
        }
        fields {
            pub _clipStart_k__BackingField: f64,
            pub _clipEnd_k__BackingField: f64,
            pub scrubbing: bool,
            pub startSeed: u32,
            pub reinit: crate::UnityEngine::VFX::VisualEffectControlClip_ReinitMode,
            pub prewarm: crate::UnityEngine::VFX::VisualEffectControlClip_PrewarmClipSettings,
            pub clipEvents: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::VFX::VisualEffectControlClip_ClipEvent>>,
            pub singleEvents: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::VFX::VisualEffectPlayableSerializedEvent>>,
        }
        types {
            #[cfg(feature = "UnityEngine+VFX+VisualEffectControlClip+ClipEvent")]
            pub ClipEvent = crate::UnityEngine::VFX::VisualEffectControlClip_ClipEvent;
            #[cfg(feature = "UnityEngine+VFX+VisualEffectControlClip+PrewarmClipSettings")]
            pub PrewarmClipSettings = crate::UnityEngine::VFX::VisualEffectControlClip_PrewarmClipSettings;
            #[cfg(feature = "UnityEngine+VFX+VisualEffectControlClip+ReinitMode")]
            pub ReinitMode = crate::UnityEngine::VFX::VisualEffectControlClip_ReinitMode;
        }
        methods {
            virtual(6) fn CreatePlayable(graph: crate::UnityEngine::Playables::PlayableGraph, owner: __il::Gc<crate::UnityEngine::GameObject>) -> crate::UnityEngine::Playables::Playable;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_clipCaps() -> crate::UnityEngine::Timeline::ClipCaps;
            inst fn get_clipEnd() -> f64;
            inst fn get_clipStart() -> f64;
            inst fn set_clipEnd(value: f64);
            inst fn set_clipStart(value: f64);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+VFX+VisualEffectControlClip+ClipEvent")]
cordl_type! {
    #[il2cpp("UnityEngine.VFX", "VisualEffectControlClip/ClipEvent", feature = "UnityEngine+VFX+VisualEffectControlClip+ClipEvent")]
    struct VisualEffectControlClip_ClipEvent {
        fields {
            pub editorColor: crate::UnityEngine::Color,
            pub enter: crate::UnityEngine::VFX::VisualEffectPlayableSerializedEventNoColor,
            pub _cordl_exit: crate::UnityEngine::VFX::VisualEffectPlayableSerializedEventNoColor,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+VFX+VisualEffectControlClip+PrewarmClipSettings")]
cordl_type! {
    #[il2cpp("UnityEngine.VFX", "VisualEffectControlClip/PrewarmClipSettings", feature = "UnityEngine+VFX+VisualEffectControlClip+PrewarmClipSettings")]
    struct VisualEffectControlClip_PrewarmClipSettings {
        fields {
            pub enable: bool,
            pub stepCount: u32,
            pub deltaTime: f32,
            pub eventName: __il::Gc<crate::UnityEngine::VFX::Utility::ExposedProperty>,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+VFX+VisualEffectControlClip+ReinitMode")]
cordl_type! {
    #[il2cpp("UnityEngine.VFX", "VisualEffectControlClip/ReinitMode")]
    enum VisualEffectControlClip_ReinitMode: i32 {
        None = 0i32,
        OnEnterClip = 2i32,
        OnEnterOrExitClip = 3i32,
        OnExitClip = 1i32,
    }
}
