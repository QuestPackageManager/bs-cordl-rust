use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Playables+PlayableDirector")]
cordl_type! {
    #[il2cpp("UnityEngine.Playables", "PlayableDirector", feature = "UnityEngine+Playables+PlayableDirector")]
    class PlayableDirector: crate::UnityEngine::Behaviour, marker = UnityObject {
        implements {
            crate::UnityEngine::IExposedPropertyTable,
        }
        fields {
            pub played: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::Playables::PlayableDirector>>>,
            pub paused: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::Playables::PlayableDirector>>>,
            pub stopped: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::Playables::PlayableDirector>>>,
        }
        methods {
            inst fn ClearGenericBinding(key: __il::Gc<crate::UnityEngine::Object>);
            static fn ClearGenericBinding_Injected(_unity_self: crate::System::IntPtr, key: crate::System::IntPtr);
            inst fn ClearReferenceValue(id: crate::UnityEngine::PropertyName);
            static fn ClearReferenceValue_Injected(_unity_self: crate::System::IntPtr, id: __il::ByRef<crate::UnityEngine::PropertyName>);
            inst fn DeferredEvaluate();
            inst fn Evaluate();
            inst fn EvaluateNextFrame();
            static fn EvaluateNextFrame_Injected(_unity_self: crate::System::IntPtr);
            static fn Evaluate_Injected(_unity_self: crate::System::IntPtr);
            inst fn GetGenericBinding(key: __il::Gc<crate::UnityEngine::Object>) -> __il::Gc<crate::UnityEngine::Object>;
            static fn GetGenericBinding_Injected(_unity_self: crate::System::IntPtr, key: crate::System::IntPtr) -> crate::System::IntPtr;
            inst fn GetGraphHandle() -> crate::UnityEngine::Playables::PlayableGraph;
            static fn GetGraphHandle_Injected(_unity_self: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::Playables::PlayableGraph>);
            inst fn GetPlayOnAwake() -> bool;
            static fn GetPlayOnAwake_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn GetPlayState() -> crate::UnityEngine::Playables::PlayState;
            static fn GetPlayState_Injected(_unity_self: crate::System::IntPtr) -> crate::UnityEngine::Playables::PlayState;
            inst fn GetReferenceValue(id: crate::UnityEngine::PropertyName, idValid: __il::ByRefMut<bool>) -> __il::Gc<crate::UnityEngine::Object>;
            static fn GetReferenceValue_Injected(_unity_self: crate::System::IntPtr, id: __il::ByRef<crate::UnityEngine::PropertyName>, idValid: __il::ByRefMut<bool>) -> crate::System::IntPtr;
            inst fn GetWrapMode() -> crate::UnityEngine::Playables::DirectorWrapMode;
            static fn GetWrapMode_Injected(_unity_self: crate::System::IntPtr) -> crate::UnityEngine::Playables::DirectorWrapMode;
            inst fn HasGenericBinding(key: __il::Gc<crate::UnityEngine::Object>) -> bool;
            static fn HasGenericBinding_Injected(_unity_self: crate::System::IntPtr, key: crate::System::IntPtr) -> bool;
            inst fn Internal_GetPlayableAsset() -> __il::Gc<crate::UnityEngine::ScriptableObject>;
            static fn Internal_GetPlayableAsset_Injected(_unity_self: crate::System::IntPtr) -> crate::System::IntPtr;
            inst fn Internal_SetGenericBinding(key: __il::Gc<crate::UnityEngine::Object>, value: __il::Gc<crate::UnityEngine::Object>);
            static fn Internal_SetGenericBinding_Injected(_unity_self: crate::System::IntPtr, key: crate::System::IntPtr, value: crate::System::IntPtr);
            ctor fn New();
            inst fn Pause();
            static fn Pause_Injected(_unity_self: crate::System::IntPtr);
            inst fn PlayOnFrame(frameRate: crate::UnityEngine::Playables::FrameRate);
            static fn PlayOnFrame_Injected(_unity_self: crate::System::IntPtr, frameRate: __il::ByRef<crate::UnityEngine::Playables::FrameRate>);
            inst fn Play_3() = "Play";
            inst fn Play_FrameRate0(frameRate: crate::UnityEngine::Playables::FrameRate) = "Play";
            static fn Play_Injected(_unity_self: crate::System::IntPtr);
            inst fn Play_PlayableAsset1(asset: __il::Gc<crate::UnityEngine::Playables::PlayableAsset>) = "Play";
            inst fn Play_PlayableAsset_DirectorWrapMode2(asset: __il::Gc<crate::UnityEngine::Playables::PlayableAsset>, mode: crate::UnityEngine::Playables::DirectorWrapMode) = "Play";
            inst fn ProcessPendingGraphChanges();
            static fn ProcessPendingGraphChanges_Injected(_unity_self: crate::System::IntPtr);
            inst fn RebindPlayableGraphOutputs();
            static fn RebindPlayableGraphOutputs_Injected(_unity_self: crate::System::IntPtr);
            inst fn RebuildGraph();
            static fn RebuildGraph_Injected(_unity_self: crate::System::IntPtr);
            static fn ResetFrameTiming();
            inst fn Resume();
            static fn Resume_Injected(_unity_self: crate::System::IntPtr);
            inst fn SendOnPlayableDirectorPause();
            inst fn SendOnPlayableDirectorPlay();
            inst fn SendOnPlayableDirectorStop();
            inst fn SetGenericBinding(key: __il::Gc<crate::UnityEngine::Object>, value: __il::Gc<crate::UnityEngine::Object>);
            inst fn SetPlayOnAwake(on: bool);
            static fn SetPlayOnAwake_Injected(_unity_self: crate::System::IntPtr, on: bool);
            inst fn SetPlayableAsset(asset: __il::Gc<crate::UnityEngine::ScriptableObject>);
            static fn SetPlayableAsset_Injected(_unity_self: crate::System::IntPtr, asset: crate::System::IntPtr);
            inst fn SetReferenceValue(id: crate::UnityEngine::PropertyName, value: __il::Gc<crate::UnityEngine::Object>);
            static fn SetReferenceValue_Injected(_unity_self: crate::System::IntPtr, id: __il::ByRef<crate::UnityEngine::PropertyName>, value: crate::System::IntPtr);
            inst fn SetWrapMode(mode: crate::UnityEngine::Playables::DirectorWrapMode);
            static fn SetWrapMode_Injected(_unity_self: crate::System::IntPtr, mode: crate::UnityEngine::Playables::DirectorWrapMode);
            inst fn Stop();
            static fn Stop_Injected(_unity_self: crate::System::IntPtr);
            inst fn _ctor() = ".ctor";
            inst fn add_paused(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::Playables::PlayableDirector>>>);
            inst fn add_played(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::Playables::PlayableDirector>>>);
            inst fn add_stopped(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::Playables::PlayableDirector>>>);
            inst fn get_duration() -> f64;
            static fn get_duration_Injected(_unity_self: crate::System::IntPtr) -> f64;
            inst fn get_extrapolationMode() -> crate::UnityEngine::Playables::DirectorWrapMode;
            inst fn get_initialTime() -> f64;
            static fn get_initialTime_Injected(_unity_self: crate::System::IntPtr) -> f64;
            inst fn get_playOnAwake() -> bool;
            inst fn get_playableAsset() -> __il::Gc<crate::UnityEngine::Playables::PlayableAsset>;
            inst fn get_playableGraph() -> crate::UnityEngine::Playables::PlayableGraph;
            inst fn get_state() -> crate::UnityEngine::Playables::PlayState;
            inst fn get_time() -> f64;
            inst fn get_timeUpdateMode() -> crate::UnityEngine::Playables::DirectorUpdateMode;
            static fn get_timeUpdateMode_Injected(_unity_self: crate::System::IntPtr) -> crate::UnityEngine::Playables::DirectorUpdateMode;
            static fn get_time_Injected(_unity_self: crate::System::IntPtr) -> f64;
            inst fn remove_paused(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::Playables::PlayableDirector>>>);
            inst fn remove_played(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::Playables::PlayableDirector>>>);
            inst fn remove_stopped(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::Playables::PlayableDirector>>>);
            inst fn set_extrapolationMode(value: crate::UnityEngine::Playables::DirectorWrapMode);
            inst fn set_initialTime(value: f64);
            static fn set_initialTime_Injected(_unity_self: crate::System::IntPtr, value: f64);
            inst fn set_playOnAwake(value: bool);
            inst fn set_playableAsset(value: __il::Gc<crate::UnityEngine::Playables::PlayableAsset>);
            inst fn set_time(value: f64);
            inst fn set_timeUpdateMode(value: crate::UnityEngine::Playables::DirectorUpdateMode);
            static fn set_timeUpdateMode_Injected(_unity_self: crate::System::IntPtr, value: crate::UnityEngine::Playables::DirectorUpdateMode);
            static fn set_time_Injected(_unity_self: crate::System::IntPtr, value: f64);
        }
    }
}
