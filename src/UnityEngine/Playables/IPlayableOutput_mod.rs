use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Playables+IPlayableOutput")]
cordl_type! {
    #[il2cpp("UnityEngine.Playables", "IPlayableOutput", feature = "UnityEngine+Playables+IPlayableOutput")]
    interface IPlayableOutput, contract = IPlayableOutput_Methods {
        methods {
            virtual(0) fn GetHandle() -> crate::UnityEngine::Playables::PlayableOutputHandle;
        }
    }
}
