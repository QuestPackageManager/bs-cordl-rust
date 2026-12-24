use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Timeline+Marker")]
cordl_type! {
    #[il2cpp("UnityEngine.Timeline", "Marker", feature = "UnityEngine+Timeline+Marker")]
    class Marker: crate::UnityEngine::ScriptableObject, contract = Marker_Methods, marker = UnityObject {
        implements {
            crate::UnityEngine::Timeline::IMarker,
        }
        fields {
            pub m_Time: f64,
            pub _parent_k__BackingField: __il::Gc<crate::UnityEngine::Timeline::TrackAsset>,
        }
        methods {
            ctor fn New();
            virtual(8) fn OnInitialize(aPent: __il::Gc<crate::UnityEngine::Timeline::TrackAsset>);
            inst fn UnityEngine_Timeline_IMarker_Initialize(parentTrack: __il::Gc<crate::UnityEngine::Timeline::TrackAsset>) = "UnityEngine.Timeline.IMarker.Initialize";
            inst fn _ctor() = ".ctor";
            inst fn get_parent() -> __il::Gc<crate::UnityEngine::Timeline::TrackAsset>;
            inst fn get_time() -> f64;
            inst fn set_parent(value: __il::Gc<crate::UnityEngine::Timeline::TrackAsset>);
            inst fn set_time(value: f64);
        }
    }
}
