use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Animations+AnimationPlayableExtensions")]
cordl_type! {
    #[il2cpp("UnityEngine.Animations", "AnimationPlayableExtensions", feature = "UnityEngine+Animations+AnimationPlayableExtensions")]
    class AnimationPlayableExtensions: __il::Il2CppObject {
        methods {
            static fn SetAnimatedProperties<U>(playable: U, clip: __il::Gc<crate::UnityEngine::AnimationClip>);
            static fn SetAnimatedPropertiesInternal(playable: __il::ByRefMut<crate::UnityEngine::Playables::PlayableHandle>, animatedProperties: __il::Gc<crate::UnityEngine::AnimationClip>);
            static fn SetAnimatedPropertiesInternal_Injected(playable: __il::ByRefMut<crate::UnityEngine::Playables::PlayableHandle>, animatedProperties: crate::System::IntPtr);
        }
    }
}
