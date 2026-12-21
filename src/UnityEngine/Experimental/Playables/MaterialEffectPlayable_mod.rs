use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Experimental+Playables+MaterialEffectPlayable")]
cordl_type! {
    #[il2cpp("UnityEngine.Experimental.Playables", "MaterialEffectPlayable", feature = "UnityEngine+Experimental+Playables+MaterialEffectPlayable")]
    struct MaterialEffectPlayable {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::Experimental::Playables::MaterialEffectPlayable>,
            crate::UnityEngine::Playables::IPlayable,
        }
        fields {
            pub m_Handle: crate::UnityEngine::Playables::PlayableHandle,
        }
        methods {
            inst fn Equals(other: crate::UnityEngine::Experimental::Playables::MaterialEffectPlayable) -> bool;
            inst fn GetHandle() -> crate::UnityEngine::Playables::PlayableHandle;
        }
    }
}
