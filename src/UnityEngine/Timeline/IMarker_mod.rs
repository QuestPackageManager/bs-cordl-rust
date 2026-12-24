use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Timeline+IMarker")]
cordl_type! {
    #[il2cpp("UnityEngine.Timeline", "IMarker", feature = "UnityEngine+Timeline+IMarker")]
    interface IMarker, contract = IMarker_Methods {
        methods {
            virtual(3) fn Initialize(parent: __il::Gc<crate::UnityEngine::Timeline::TrackAsset>);
            virtual(2) fn get_parent() -> __il::Gc<crate::UnityEngine::Timeline::TrackAsset>;
            virtual(0) fn get_time() -> f64;
            virtual(1) fn set_time(value: f64);
        }
    }
}
