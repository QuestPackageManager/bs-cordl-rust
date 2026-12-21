use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Experimental+Playables+CameraPlayable")]
cordl_type! {
    #[il2cpp("UnityEngine.Experimental.Playables", "CameraPlayable", feature = "UnityEngine+Experimental+Playables+CameraPlayable")]
    struct CameraPlayable {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::Experimental::Playables::CameraPlayable>,
            crate::UnityEngine::Playables::IPlayable,
        }
        fields {
            pub m_Handle: crate::UnityEngine::Playables::PlayableHandle,
        }
        methods {
            inst fn Equals(other: crate::UnityEngine::Experimental::Playables::CameraPlayable) -> bool;
            inst fn GetHandle() -> crate::UnityEngine::Playables::PlayableHandle;
        }
    }
}
