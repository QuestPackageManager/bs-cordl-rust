use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Timeline+GroupTrack")]
cordl_type! {
    #[il2cpp("UnityEngine.Timeline", "GroupTrack", feature = "UnityEngine+Timeline+GroupTrack")]
    class GroupTrack: crate::UnityEngine::Timeline::TrackAsset, marker = UnityObject {
        methods {
            virtual(33) fn CanCompileClips() -> bool;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(8) fn get_outputs() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::UnityEngine::Playables::PlayableBinding>>;
        }
    }
}
