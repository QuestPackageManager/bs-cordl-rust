use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Timeline+TrackAssetExtensions")]
cordl_type! {
    #[il2cpp("UnityEngine.Timeline", "TrackAssetExtensions", feature = "UnityEngine+Timeline+TrackAssetExtensions")]
    class TrackAssetExtensions: __il::Il2CppObject {
        methods {
            static fn ComputeBlendsFromOverlaps(asset: __il::Gc<crate::UnityEngine::Timeline::TrackAsset>, force: bool);
            static fn GetGroup(asset: __il::Gc<crate::UnityEngine::Timeline::TrackAsset>) -> __il::Gc<crate::UnityEngine::Timeline::GroupTrack>;
            static fn SetGroup(asset: __il::Gc<crate::UnityEngine::Timeline::TrackAsset>, group: __il::Gc<crate::UnityEngine::Timeline::GroupTrack>);
        }
    }
}
