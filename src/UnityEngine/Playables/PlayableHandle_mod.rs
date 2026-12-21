use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Playables+PlayableHandle")]
cordl_type! {
    #[il2cpp("UnityEngine.Playables", "PlayableHandle", feature = "UnityEngine+Playables+PlayableHandle")]
    struct PlayableHandle {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::Playables::PlayableHandle>,
        }
        fields {
            pub m_Handle: crate::System::IntPtr,
            pub m_Version: u32,
        }
        methods {
            inst fn CheckInputBounds__cordl_bool1(inputIndex: i32, acceptAny: bool) -> bool = "CheckInputBounds";
            inst fn CheckInputBounds_i32_0(inputIndex: i32) -> bool = "CheckInputBounds";
            static fn CompareVersion(lhs: crate::UnityEngine::Playables::PlayableHandle, rhs: crate::UnityEngine::Playables::PlayableHandle) -> bool;
            virtual(0) fn Equals_Il2CppObject0(p: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_PlayableHandle1(other: crate::UnityEngine::Playables::PlayableHandle) -> bool = "Equals";
            inst fn GetDuration() -> f64;
            inst fn GetGraph() -> crate::UnityEngine::Playables::PlayableGraph;
            static fn GetGraph_Injected(_unity_self: __il::ByRefMut<crate::UnityEngine::Playables::PlayableHandle>, ret: __il::ByRefMut<crate::UnityEngine::Playables::PlayableGraph>);
            virtual(2) fn GetHashCode() -> i32;
            inst fn GetInput(inputPort: i32) -> crate::UnityEngine::Playables::Playable;
            inst fn GetInputCount() -> i32;
            inst fn GetInputHandle(index: i32) -> crate::UnityEngine::Playables::PlayableHandle;
            static fn GetInputHandle_Injected(_unity_self: __il::ByRefMut<crate::UnityEngine::Playables::PlayableHandle>, index: i32, ret: __il::ByRefMut<crate::UnityEngine::Playables::PlayableHandle>);
            inst fn GetInputWeight(inputIndex: i32) -> f32;
            inst fn GetInputWeightFromIndex(index: i32) -> f32;
            inst fn GetObject<T>() -> T;
            inst fn GetOutput(outputPort: i32) -> crate::UnityEngine::Playables::Playable;
            inst fn GetOutputHandle(index: i32) -> crate::UnityEngine::Playables::PlayableHandle;
            static fn GetOutputHandle_Injected(_unity_self: __il::ByRefMut<crate::UnityEngine::Playables::PlayableHandle>, index: i32, ret: __il::ByRefMut<crate::UnityEngine::Playables::PlayableHandle>);
            inst fn GetPlayState() -> crate::UnityEngine::Playables::PlayState;
            inst fn GetPlayableType() -> __il::Gc<crate::System::Type>;
            inst fn GetPreviousTime() -> f64;
            inst fn GetScriptInstance() -> __il::Gc<__il::Il2CppObject>;
            inst fn GetTime() -> f64;
            inst fn GetTimeWrapMode() -> crate::UnityEngine::Playables::DirectorWrapMode;
            inst fn IsDone() -> bool;
            inst fn IsPlayableOfType<T>() -> bool;
            inst fn IsValid() -> bool;
            inst fn Pause();
            inst fn Play();
            inst fn SetDone(value: bool);
            inst fn SetDuration(value: f64);
            inst fn SetInputCount(value: i32);
            inst fn SetInputWeightFromIndex(index: i32, weight: f32);
            static fn SetInputWeight_Injected(_unity_self: __il::ByRefMut<crate::UnityEngine::Playables::PlayableHandle>, input: __il::ByRef<crate::UnityEngine::Playables::PlayableHandle>, weight: f32);
            inst fn SetInputWeight_PlayableHandle1(input: crate::UnityEngine::Playables::PlayableHandle, weight: f32) = "SetInputWeight";
            inst fn SetInputWeight_i32_0(inputIndex: i32, weight: f32) -> bool = "SetInputWeight";
            inst fn SetPropagateSetTime(value: bool);
            inst fn SetScriptInstance(scriptInstance: __il::Gc<__il::Il2CppObject>);
            inst fn SetSpeed(value: f64);
            inst fn SetTime(value: f64);
            inst fn SetTimeWrapMode(mode: crate::UnityEngine::Playables::DirectorWrapMode);
            inst fn SetTraversalMode(mode: crate::UnityEngine::Playables::PlayableTraversalMode);
            static fn get_Null() -> crate::UnityEngine::Playables::PlayableHandle;
            static fn op_Equality(x: crate::UnityEngine::Playables::PlayableHandle, y: crate::UnityEngine::Playables::PlayableHandle) -> bool;
        }
    }
}
