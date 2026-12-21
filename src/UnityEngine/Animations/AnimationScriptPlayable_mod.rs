use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Animations+AnimationScriptPlayable")]
cordl_type! {
    #[il2cpp("UnityEngine.Animations", "AnimationScriptPlayable", feature = "UnityEngine+Animations+AnimationScriptPlayable")]
    struct AnimationScriptPlayable {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::Animations::AnimationScriptPlayable>,
            crate::UnityEngine::Playables::IPlayable,
        }
        fields {
            pub m_Handle: crate::UnityEngine::Playables::PlayableHandle,
        }
        methods {
            inst fn Equals(other: crate::UnityEngine::Animations::AnimationScriptPlayable) -> bool;
            inst fn GetHandle() -> crate::UnityEngine::Playables::PlayableHandle;
            inst fn _ctor(handle: crate::UnityEngine::Playables::PlayableHandle) = ".ctor";
        }
    }
}
