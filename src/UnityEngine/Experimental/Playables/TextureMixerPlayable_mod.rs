use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Experimental+Playables+TextureMixerPlayable")]
cordl_type! {
    #[il2cpp("UnityEngine.Experimental.Playables", "TextureMixerPlayable", feature = "UnityEngine+Experimental+Playables+TextureMixerPlayable")]
    struct TextureMixerPlayable {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::Experimental::Playables::TextureMixerPlayable>,
            crate::UnityEngine::Playables::IPlayable,
        }
        fields {
            pub m_Handle: crate::UnityEngine::Playables::PlayableHandle,
        }
        methods {
            inst fn Equals(other: crate::UnityEngine::Experimental::Playables::TextureMixerPlayable) -> bool;
            inst fn GetHandle() -> crate::UnityEngine::Playables::PlayableHandle;
        }
    }
}
