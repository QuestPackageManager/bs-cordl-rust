use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Playables+PlayableAsset")]
cordl_type! {
    #[il2cpp("UnityEngine.Playables", "PlayableAsset", feature = "UnityEngine+Playables+PlayableAsset")]
    class PlayableAsset: crate::UnityEngine::ScriptableObject, contract = PlayableAsset_Methods, marker = UnityObject {
        implements {
            crate::UnityEngine::Playables::IPlayableAsset,
        }
        methods {
            abstract(6) fn CreatePlayable(graph: crate::UnityEngine::Playables::PlayableGraph, owner: __il::Gc<crate::UnityEngine::GameObject>) -> crate::UnityEngine::Playables::Playable;
            static fn Internal_CreatePlayable(asset: __il::Gc<crate::UnityEngine::Playables::PlayableAsset>, graph: crate::UnityEngine::Playables::PlayableGraph, go: __il::Gc<crate::UnityEngine::GameObject>, ptr: crate::System::IntPtr);
            static fn Internal_GetPlayableAssetDuration(asset: __il::Gc<crate::UnityEngine::Playables::PlayableAsset>, ptrToDouble: crate::System::IntPtr);
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(7) fn get_duration() -> f64;
            virtual(8) fn get_outputs() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::UnityEngine::Playables::PlayableBinding>>;
        }
    }
}
