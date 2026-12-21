use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Animations+AnimationPlayableBinding")]
cordl_type! {
    #[il2cpp("UnityEngine.Animations", "AnimationPlayableBinding", feature = "UnityEngine+Animations+AnimationPlayableBinding")]
    class AnimationPlayableBinding: __il::Il2CppObject {
        methods {
            static fn Create(name: __il::Gc<__il::Il2CppString>, key: __il::Gc<crate::UnityEngine::Object>) -> crate::UnityEngine::Playables::PlayableBinding;
            static fn CreateAnimationOutput(graph: crate::UnityEngine::Playables::PlayableGraph, name: __il::Gc<__il::Il2CppString>) -> crate::UnityEngine::Playables::PlayableOutput;
        }
    }
}
