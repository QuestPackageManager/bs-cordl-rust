use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Playables+PlayableExtensions")]
cordl_type! {
    #[il2cpp("UnityEngine.Playables", "PlayableExtensions", feature = "UnityEngine+Playables+PlayableExtensions")]
    class PlayableExtensions: __il::Il2CppObject {
        methods {
            static fn GetDuration<U>(playable: U) -> f64;
            static fn GetGraph<U>(playable: U) -> crate::UnityEngine::Playables::PlayableGraph;
            static fn GetInput<U>(playable: U, inputPort: i32) -> crate::UnityEngine::Playables::Playable;
            static fn GetInputCount<U>(playable: U) -> i32;
            static fn GetInputWeight<U>(playable: U, inputIndex: i32) -> f32;
            static fn GetOutput<U>(playable: U, outputPort: i32) -> crate::UnityEngine::Playables::Playable;
            static fn GetPlayState<U>(playable: U) -> crate::UnityEngine::Playables::PlayState;
            static fn GetPreviousTime<U>(playable: U) -> f64;
            static fn GetTime<U>(playable: U) -> f64;
            static fn GetTimeWrapMode<U>(playable: U) -> crate::UnityEngine::Playables::DirectorWrapMode;
            static fn IsDone<U>(playable: U) -> bool;
            static fn IsValid<U>(playable: U) -> bool;
            static fn Pause<U>(playable: U);
            static fn Play<U>(playable: U);
            static fn SetDuration<U>(playable: U, value: f64);
            static fn SetInputCount<U>(playable: U, value: i32);
            static fn SetInputWeight_V1<U, V>(playable: U, input: V, weight: f32) = "SetInputWeight";
            static fn SetInputWeight_i32_0<U>(playable: U, inputIndex: i32, weight: f32) = "SetInputWeight";
            static fn SetPropagateSetTime<U>(playable: U, value: bool);
            static fn SetSpeed<U>(playable: U, value: f64);
            static fn SetTime<U>(playable: U, value: f64);
            static fn SetTimeWrapMode<U>(playable: U, value: crate::UnityEngine::Playables::DirectorWrapMode);
            static fn SetTraversalMode<U>(playable: U, mode: crate::UnityEngine::Playables::PlayableTraversalMode);
        }
    }
}
