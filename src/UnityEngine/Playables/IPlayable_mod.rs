use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Playables+IPlayable")]
cordl_type! {
    #[il2cpp("UnityEngine.Playables", "IPlayable", feature = "UnityEngine+Playables+IPlayable")]
    interface IPlayable, contract = IPlayable_Methods {
        methods {
            virtual(0) fn GetHandle() -> crate::UnityEngine::Playables::PlayableHandle;
        }
    }
}
