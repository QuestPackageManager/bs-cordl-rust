use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Animations+AnimationPosePlayable")]
cordl_type! {
    #[il2cpp("UnityEngine.Animations", "AnimationPosePlayable", feature = "UnityEngine+Animations+AnimationPosePlayable")]
    struct AnimationPosePlayable {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::Animations::AnimationPosePlayable>,
            crate::UnityEngine::Playables::IPlayable,
        }
        fields {
            pub m_Handle: crate::UnityEngine::Playables::PlayableHandle,
        }
        methods {
            inst fn Equals(other: crate::UnityEngine::Animations::AnimationPosePlayable) -> bool;
            inst fn GetHandle() -> crate::UnityEngine::Playables::PlayableHandle;
            inst fn _ctor(handle: crate::UnityEngine::Playables::PlayableHandle) = ".ctor";
        }
    }
}
