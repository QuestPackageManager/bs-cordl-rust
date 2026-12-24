use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Timeline+AudioTrack")]
cordl_type! {
    #[il2cpp("UnityEngine.Timeline", "AudioTrack", feature = "UnityEngine+Timeline+AudioTrack")]
    class AudioTrack: crate::UnityEngine::Timeline::TrackAsset, marker = UnityObject {
        fields {
            pub m_TrackProperties: __il::Gc<crate::UnityEngine::Timeline::AudioMixerProperties>,
        }
        methods {
            virtual(25) fn CompileClips(graph: crate::UnityEngine::Playables::PlayableGraph, go: __il::Gc<crate::UnityEngine::GameObject>, timelineClips: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::UnityEngine::Timeline::TimelineClip>>>, tree: __il::Gc<crate::UnityEngine::Timeline::IntervalTree_1<__il::Gc<crate::UnityEngine::Timeline::RuntimeElement>>>) -> crate::UnityEngine::Playables::Playable;
            inst fn CreateClip(clip: __il::Gc<crate::UnityEngine::AudioClip>) -> __il::Gc<crate::UnityEngine::Timeline::TimelineClip>;
            ctor fn New();
            inst fn OnValidate();
            inst fn _ctor() = ".ctor";
            virtual(8) fn get_outputs() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::UnityEngine::Playables::PlayableBinding>>;
        }
    }
}
