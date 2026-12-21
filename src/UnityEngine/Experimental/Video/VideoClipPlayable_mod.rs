use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Experimental+Video+VideoClipPlayable")]
cordl_type! {
    #[il2cpp("UnityEngine.Experimental.Video", "VideoClipPlayable", feature = "UnityEngine+Experimental+Video+VideoClipPlayable")]
    struct VideoClipPlayable {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::Experimental::Video::VideoClipPlayable>,
            crate::UnityEngine::Playables::IPlayable,
        }
        fields {
            pub m_Handle: crate::UnityEngine::Playables::PlayableHandle,
        }
        methods {
            inst fn Equals(other: crate::UnityEngine::Experimental::Video::VideoClipPlayable) -> bool;
            inst fn GetHandle() -> crate::UnityEngine::Playables::PlayableHandle;
        }
    }
}
