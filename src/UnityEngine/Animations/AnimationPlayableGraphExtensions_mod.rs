use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Animations+AnimationPlayableGraphExtensions")]
cordl_type! {
    #[il2cpp("UnityEngine.Animations", "AnimationPlayableGraphExtensions", feature = "UnityEngine+Animations+AnimationPlayableGraphExtensions")]
    class AnimationPlayableGraphExtensions: __il::Il2CppObject {
        methods {
            static fn InternalCreateAnimationOutput(graph: __il::ByRefMut<crate::UnityEngine::Playables::PlayableGraph>, name: __il::Gc<__il::Il2CppString>, handle: __il::ByRefMut<crate::UnityEngine::Playables::PlayableOutputHandle>) -> bool;
            static fn InternalCreateAnimationOutput_Injected(graph: __il::ByRefMut<crate::UnityEngine::Playables::PlayableGraph>, name: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, handle: __il::ByRefMut<crate::UnityEngine::Playables::PlayableOutputHandle>) -> bool;
        }
    }
}
