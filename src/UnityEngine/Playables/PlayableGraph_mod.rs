use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Playables+PlayableGraph")]
cordl_type! {
    #[il2cpp("UnityEngine.Playables", "PlayableGraph", feature = "UnityEngine+Playables+PlayableGraph")]
    struct PlayableGraph {
        fields {
            pub m_Handle: crate::System::IntPtr,
            pub m_Version: u32,
        }
        methods {
            inst fn Connect<U, V>(source: U, sourceOutputPort: i32, destination: V, destinationInputPort: i32) -> bool;
            inst fn ConnectInternal(source: crate::UnityEngine::Playables::PlayableHandle, sourceOutputPort: i32, destination: crate::UnityEngine::Playables::PlayableHandle, destinationInputPort: i32) -> bool;
            static fn ConnectInternal_Injected(_unity_self: __il::ByRefMut<crate::UnityEngine::Playables::PlayableGraph>, source: __il::ByRef<crate::UnityEngine::Playables::PlayableHandle>, sourceOutputPort: i32, destination: __il::ByRef<crate::UnityEngine::Playables::PlayableHandle>, destinationInputPort: i32) -> bool;
            inst fn CreatePlayableHandle() -> crate::UnityEngine::Playables::PlayableHandle;
            static fn CreatePlayableHandle_Injected(_unity_self: __il::ByRefMut<crate::UnityEngine::Playables::PlayableGraph>, ret: __il::ByRefMut<crate::UnityEngine::Playables::PlayableHandle>);
            inst fn CreateScriptOutputInternal(name: __il::Gc<__il::Il2CppString>, handle: __il::ByRefMut<crate::UnityEngine::Playables::PlayableOutputHandle>) -> bool;
            static fn CreateScriptOutputInternal_Injected(_unity_self: __il::ByRefMut<crate::UnityEngine::Playables::PlayableGraph>, name: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, handle: __il::ByRefMut<crate::UnityEngine::Playables::PlayableOutputHandle>) -> bool;
            inst fn Evaluate_0() = "Evaluate";
            inst fn Evaluate_f32_1(deltaTime: f32) = "Evaluate";
            inst fn GetFrameRate() -> crate::UnityEngine::Playables::FrameRate;
            static fn GetFrameRate_Injected(_unity_self: __il::ByRefMut<crate::UnityEngine::Playables::PlayableGraph>, ret: __il::ByRefMut<crate::UnityEngine::Playables::FrameRate>);
            inst fn GetPlayableCount() -> i32;
            inst fn GetResolver() -> __il::Gc<crate::UnityEngine::IExposedPropertyTable>;
            inst fn GetRootPlayable(index: i32) -> crate::UnityEngine::Playables::Playable;
            inst fn GetRootPlayableCount() -> i32;
            inst fn GetRootPlayableInternal(index: i32) -> crate::UnityEngine::Playables::PlayableHandle;
            static fn GetRootPlayableInternal_Injected(_unity_self: __il::ByRefMut<crate::UnityEngine::Playables::PlayableGraph>, index: i32, ret: __il::ByRefMut<crate::UnityEngine::Playables::PlayableHandle>);
            inst fn IsMatchFrameRateEnabled() -> bool;
            inst fn IsPlaying() -> bool;
            inst fn IsValid() -> bool;
            inst fn SynchronizeEvaluation(playable: crate::UnityEngine::Playables::PlayableGraph);
            static fn SynchronizeEvaluation_Injected(_unity_self: __il::ByRefMut<crate::UnityEngine::Playables::PlayableGraph>, playable: __il::ByRef<crate::UnityEngine::Playables::PlayableGraph>);
        }
    }
}
