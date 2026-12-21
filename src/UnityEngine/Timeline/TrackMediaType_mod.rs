use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Timeline+TrackMediaType")]
cordl_type! {
    #[il2cpp("UnityEngine.Timeline", "TrackMediaType", feature = "UnityEngine+Timeline+TrackMediaType")]
    class TrackMediaType: crate::System::Attribute {
        fields {
            pub m_MediaType: crate::UnityEngine::Timeline::TimelineAsset_MediaType,
        }
        methods {
            ctor fn New(mt: crate::UnityEngine::Timeline::TimelineAsset_MediaType);
            inst fn _ctor(mt: crate::UnityEngine::Timeline::TimelineAsset_MediaType) = ".ctor";
        }
    }
}
