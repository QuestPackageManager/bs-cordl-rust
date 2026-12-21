use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Playables+Playable")]
cordl_type! {
    #[il2cpp("UnityEngine.Playables", "Playable", feature = "UnityEngine+Playables+Playable")]
    struct Playable {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::Playables::Playable>,
            crate::UnityEngine::Playables::IPlayable,
        }
        fields {
            pub m_Handle: crate::UnityEngine::Playables::PlayableHandle,
        }
        methods {
            static fn Create(graph: crate::UnityEngine::Playables::PlayableGraph, inputCount: i32) -> crate::UnityEngine::Playables::Playable;
            inst fn Equals(other: crate::UnityEngine::Playables::Playable) -> bool;
            inst fn GetHandle() -> crate::UnityEngine::Playables::PlayableHandle;
            inst fn GetPlayableType() -> __il::Gc<crate::System::Type>;
            inst fn IsPlayableOfType<T>() -> bool;
            inst fn _ctor(handle: crate::UnityEngine::Playables::PlayableHandle) = ".ctor";
            static fn get_Null() -> crate::UnityEngine::Playables::Playable;
        }
    }
}
