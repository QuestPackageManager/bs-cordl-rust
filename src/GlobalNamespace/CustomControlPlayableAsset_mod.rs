use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_CustomControlPlayableAsset")]
cordl_type! {
    #[il2cpp("", "CustomControlPlayableAsset", feature = "CustomControlPlayableAsset")]
    class CustomControlPlayableAsset: crate::UnityEngine::Timeline::ControlPlayableAsset, marker = UnityObject {
        implements {
            crate::UnityEngine::Timeline::ITimelineClipAsset,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_clipCaps() -> crate::UnityEngine::Timeline::ClipCaps;
        }
    }
}
