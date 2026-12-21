use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Animations+AnimationLayerMixerPlayable")]
cordl_type! {
    #[il2cpp("UnityEngine.Animations", "AnimationLayerMixerPlayable", feature = "UnityEngine+Animations+AnimationLayerMixerPlayable")]
    struct AnimationLayerMixerPlayable {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::Animations::AnimationLayerMixerPlayable>,
            crate::UnityEngine::Playables::IPlayable,
        }
        fields {
            pub m_Handle: crate::UnityEngine::Playables::PlayableHandle,
        }
        methods {
            static fn Create(graph: crate::UnityEngine::Playables::PlayableGraph, inputCount: i32, singleLayerOptimization: bool) -> crate::UnityEngine::Animations::AnimationLayerMixerPlayable;
            static fn CreateHandle(graph: crate::UnityEngine::Playables::PlayableGraph, inputCount: i32) -> crate::UnityEngine::Playables::PlayableHandle;
            static fn CreateHandleInternal(graph: crate::UnityEngine::Playables::PlayableGraph, handle: __il::ByRefMut<crate::UnityEngine::Playables::PlayableHandle>) -> bool;
            static fn CreateHandleInternal_Injected(graph: __il::ByRef<crate::UnityEngine::Playables::PlayableGraph>, handle: __il::ByRefMut<crate::UnityEngine::Playables::PlayableHandle>) -> bool;
            inst fn Equals(other: crate::UnityEngine::Animations::AnimationLayerMixerPlayable) -> bool;
            inst fn GetHandle() -> crate::UnityEngine::Playables::PlayableHandle;
            inst fn SetLayerMaskFromAvatarMask(layerIndex: u32, mask: __il::Gc<crate::UnityEngine::AvatarMask>);
            static fn SetLayerMaskFromAvatarMaskInternal(handle: __il::ByRefMut<crate::UnityEngine::Playables::PlayableHandle>, layerIndex: u32, mask: __il::Gc<crate::UnityEngine::AvatarMask>);
            static fn SetLayerMaskFromAvatarMaskInternal_Injected(handle: __il::ByRefMut<crate::UnityEngine::Playables::PlayableHandle>, layerIndex: u32, mask: crate::System::IntPtr);
            static fn SetSingleLayerOptimizationInternal(handle: __il::ByRefMut<crate::UnityEngine::Playables::PlayableHandle>, value: bool);
            inst fn _ctor(handle: crate::UnityEngine::Playables::PlayableHandle, singleLayerOptimization: bool) = ".ctor";
            static fn op_Implicit(playable: crate::UnityEngine::Animations::AnimationLayerMixerPlayable) -> crate::UnityEngine::Playables::Playable;
        }
    }
}
