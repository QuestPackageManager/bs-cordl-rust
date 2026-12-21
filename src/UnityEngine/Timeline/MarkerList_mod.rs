use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Timeline+MarkerList")]
cordl_type! {
    #[il2cpp("UnityEngine.Timeline", "MarkerList", feature = "UnityEngine+Timeline+MarkerList")]
    struct MarkerList {
        implements {
            crate::UnityEngine::ISerializationCallbackReceiver,
        }
        fields {
            pub m_Objects: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::ScriptableObject>>>,
            pub m_Cache: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Timeline::IMarker>>>,
            pub m_CacheDirty: bool,
            pub m_HasNotifications: bool,
        }
        methods {
            inst fn Add(item: __il::Gc<crate::UnityEngine::ScriptableObject>);
            inst fn BuildCache();
            inst fn Clear();
            inst fn Contains(item: __il::Gc<crate::UnityEngine::ScriptableObject>) -> bool;
            inst fn CreateMarker(_cordl_type: __il::Gc<crate::System::Type>, _cordl_time: f64, owner: __il::Gc<crate::UnityEngine::Timeline::TrackAsset>) -> __il::Gc<crate::UnityEngine::Timeline::IMarker>;
            inst fn GetMarkers() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::UnityEngine::Timeline::IMarker>>>;
            inst fn GetRawMarkerList() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::ScriptableObject>>>;
            inst fn HasNotifications() -> bool;
            inst fn Remove_IMarker0(item: __il::Gc<crate::UnityEngine::Timeline::IMarker>) -> bool = "Remove";
            inst fn Remove_ScriptableObject_TimelineAsset_PlayableAsset1(item: __il::Gc<crate::UnityEngine::ScriptableObject>, timelineAsset: __il::Gc<crate::UnityEngine::Timeline::TimelineAsset>, thingToDirty: __il::Gc<crate::UnityEngine::Playables::PlayableAsset>) -> bool = "Remove";
            inst fn UnityEngine_ISerializationCallbackReceiver_OnAfterDeserialize() = "UnityEngine.ISerializationCallbackReceiver.OnAfterDeserialize";
            inst fn UnityEngine_ISerializationCallbackReceiver_OnBeforeSerialize() = "UnityEngine.ISerializationCallbackReceiver.OnBeforeSerialize";
            inst fn _ctor(capacity: i32) = ".ctor";
            inst fn get_Count() -> i32;
            inst fn get_Item(idx: i32) -> __il::Gc<crate::UnityEngine::Timeline::IMarker>;
            inst fn get_markers() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Timeline::IMarker>>>;
        }
    }
}
