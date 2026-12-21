use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Experimental+Playables+TexturePlayableOutput")]
cordl_type! {
    #[il2cpp("UnityEngine.Experimental.Playables", "TexturePlayableOutput", feature = "UnityEngine+Experimental+Playables+TexturePlayableOutput")]
    struct TexturePlayableOutput {
        implements {
            crate::UnityEngine::Playables::IPlayableOutput,
        }
        fields {
            pub m_Handle: crate::UnityEngine::Playables::PlayableOutputHandle,
        }
        methods {
            inst fn GetHandle() -> crate::UnityEngine::Playables::PlayableOutputHandle;
        }
    }
}
