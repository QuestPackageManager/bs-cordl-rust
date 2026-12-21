use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Animations+AnimatorControllerPlayable")]
cordl_type! {
    #[il2cpp("UnityEngine.Animations", "AnimatorControllerPlayable", feature = "UnityEngine+Animations+AnimatorControllerPlayable")]
    struct AnimatorControllerPlayable {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::Animations::AnimatorControllerPlayable>,
            crate::UnityEngine::Playables::IPlayable,
        }
        fields {
            pub m_Handle: crate::UnityEngine::Playables::PlayableHandle,
        }
        methods {
            inst fn Equals(other: crate::UnityEngine::Animations::AnimatorControllerPlayable) -> bool;
            inst fn GetHandle() -> crate::UnityEngine::Playables::PlayableHandle;
            inst fn SetHandle(handle: crate::UnityEngine::Playables::PlayableHandle);
            inst fn _ctor(handle: crate::UnityEngine::Playables::PlayableHandle) = ".ctor";
        }
    }
}
