use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+VFX+VisualEffectControlTrackController")]
cordl_type! {
    #[il2cpp("UnityEngine.VFX", "VisualEffectControlTrackController", feature = "UnityEngine+VFX+VisualEffectControlTrackController")]
    class VisualEffectControlTrackController: __il::Il2CppObject {
        fields {
            pub m_LastChunk: i32,
            pub m_LastEvent: i32,
            pub m_LastPlayableTime: f64,
            pub m_EventListIndexCache: __il::Gc<crate::System::Collections::Generic::List_1<i32>>,
            pub m_Target: __il::Gc<crate::UnityEngine::VFX::VisualEffect>,
            pub m_BackupReseedOnPlay: bool,
            pub m_BackupStartSeed: u32,
            pub m_Chunks: __il::Gc<__il::Il2CppArray<crate::UnityEngine::VFX::VisualEffectControlTrackController_Chunk>>,
        }
        consts {
            kErrorIndex: i32 = -2147483648i32;
        }
        types {
            #[cfg(feature = "UnityEngine+VFX+VisualEffectControlTrackController+Chunk")]
            pub Chunk = crate::UnityEngine::VFX::VisualEffectControlTrackController_Chunk;
            #[cfg(feature = "UnityEngine+VFX+VisualEffectControlTrackController+Clip")]
            pub Clip = crate::UnityEngine::VFX::VisualEffectControlTrackController_Clip;
            #[cfg(feature = "UnityEngine+VFX+VisualEffectControlTrackController+Event")]
            pub Event = crate::UnityEngine::VFX::VisualEffectControlTrackController_Event;
            #[cfg(feature = "UnityEngine+VFX+VisualEffectControlTrackController+VisualEffectControlPlayableBehaviourComparer")]
            pub VisualEffectControlPlayableBehaviourComparer = crate::UnityEngine::VFX::VisualEffectControlTrackController_VisualEffectControlPlayableBehaviourComparer;
        }
        methods {
            static fn ComputeAttribute(vfx: __il::Gc<crate::UnityEngine::VFX::VisualEffect>, attributes: crate::UnityEngine::VFX::EventAttributes) -> __il::Gc<crate::UnityEngine::VFX::VFXEventAttribute>;
            static fn ComputeRuntimeEvent(behavior: __il::Gc<crate::UnityEngine::VFX::VisualEffectControlPlayableBehaviour>, vfx: __il::Gc<crate::UnityEngine::VFX::VisualEffect>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::UnityEngine::VFX::VisualEffectControlTrackController_Event>>;
            static fn GetEventsIndex(chunk: crate::UnityEngine::VFX::VisualEffectControlTrackController_Chunk, minTime: f64, maxTime: f64, lastIndex: i32, eventListIndex: __il::Gc<crate::System::Collections::Generic::List_1<i32>>);
            inst fn Init(playable: crate::UnityEngine::Playables::Playable, vfx: __il::Gc<crate::UnityEngine::VFX::VisualEffect>, parentTrack: __il::Gc<crate::UnityEngine::VFX::VisualEffectControlTrack>);
            inst fn IsTimeInChunk(_cordl_time: f64, index: i32) -> bool;
            ctor fn New();
            inst fn OnEnterChunk(currentChunk: i32);
            inst fn OnLeaveChunk(previousChunkIndex: i32, leavingGoingBeforeClip: bool);
            inst fn ProcessEvent(eventIndex: i32, currentChunk: crate::UnityEngine::VFX::VisualEffectControlTrackController_Chunk);
            inst fn ProcessNoScrubbingEvents(chunk: crate::UnityEngine::VFX::VisualEffectControlTrackController_Chunk, oldTime: f64, newTime: f64);
            inst fn Release();
            inst fn RestoreVFXState(restorePause: bool, restoreSeedState: bool);
            inst fn Update(playableTime: f64, deltaTime: f32);
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+VFX+VisualEffectControlTrackController+Chunk")]
cordl_type! {
    #[il2cpp("UnityEngine.VFX", "VisualEffectControlTrackController/Chunk", feature = "UnityEngine+VFX+VisualEffectControlTrackController+Chunk")]
    struct VisualEffectControlTrackController_Chunk {
        fields {
            pub scrubbing: bool,
            pub reinitEnter: bool,
            pub reinitExit: bool,
            pub startSeed: u32,
            pub begin: f64,
            pub end: f64,
            pub prewarmCount: u32,
            pub prewarmDeltaTime: f32,
            pub prewarmOffset: f64,
            pub prewarmEvent: i32,
            pub events: __il::Gc<__il::Il2CppArray<crate::UnityEngine::VFX::VisualEffectControlTrackController_Event>>,
            pub clips: __il::Gc<__il::Il2CppArray<crate::UnityEngine::VFX::VisualEffectControlTrackController_Clip>>,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+VFX+VisualEffectControlTrackController+Clip")]
cordl_type! {
    #[il2cpp("UnityEngine.VFX", "VisualEffectControlTrackController/Clip", feature = "UnityEngine+VFX+VisualEffectControlTrackController+Clip")]
    struct VisualEffectControlTrackController_Clip {
        fields {
            pub enter: i32,
            pub _cordl_exit: i32,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+VFX+VisualEffectControlTrackController+Event")]
cordl_type! {
    #[il2cpp("UnityEngine.VFX", "VisualEffectControlTrackController/Event", feature = "UnityEngine+VFX+VisualEffectControlTrackController+Event")]
    struct VisualEffectControlTrackController_Event {
        fields {
            pub nameId: i32,
            pub attribute: __il::Gc<crate::UnityEngine::VFX::VFXEventAttribute>,
            pub _cordl_time: f64,
            pub clipIndex: i32,
            pub clipType: crate::UnityEngine::VFX::VisualEffectControlTrackController_Event_ClipType,
        }
        types {
            #[cfg(feature = "UnityEngine+VFX+VisualEffectControlTrackController+Event+ClipType")]
            pub ClipType = crate::UnityEngine::VFX::VisualEffectControlTrackController_Event_ClipType;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+VFX+VisualEffectControlTrackController+Event+ClipType")]
cordl_type! {
    #[il2cpp("UnityEngine.VFX", "VisualEffectControlTrackController/Event/ClipType")]
    enum VisualEffectControlTrackController_Event_ClipType: i32 {
        Enter = 1i32,
        Exit = 2i32,
        None = 0i32,
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+VFX+VisualEffectControlTrackController+VisualEffectControlPlayableBehaviourComparer"
)]
cordl_type! {
    #[il2cpp("UnityEngine.VFX", "VisualEffectControlTrackController/VisualEffectControlPlayableBehaviourComparer", feature = "UnityEngine+VFX+VisualEffectControlTrackController+VisualEffectControlPlayableBehaviourComparer")]
    class VisualEffectControlTrackController_VisualEffectControlPlayableBehaviourComparer: __il::Il2CppObject {
        implements {
            crate::System::Collections::Generic::IComparer_1<__il::Gc<crate::UnityEngine::VFX::VisualEffectControlPlayableBehaviour>>,
        }
        methods {
            inst fn Compare(x: __il::Gc<crate::UnityEngine::VFX::VisualEffectControlPlayableBehaviour>, y: __il::Gc<crate::UnityEngine::VFX::VisualEffectControlPlayableBehaviour>) -> i32;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
