use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Timeline+MarkerTrack")]
cordl_type! {
    #[il2cpp("UnityEngine.Timeline", "MarkerTrack", feature = "UnityEngine+Timeline+MarkerTrack")]
    class MarkerTrack: crate::UnityEngine::Timeline::TrackAsset, marker = UnityObject {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(8) fn get_outputs() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::UnityEngine::Playables::PlayableBinding>>;
        }
    }
}
