use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TimelinePauseMarker")]
cordl_type! {
    #[il2cpp("", "TimelinePauseMarker", feature = "TimelinePauseMarker")]
    class TimelinePauseMarker: crate::UnityEngine::Timeline::Marker, marker = UnityObject {
        implements {
            crate::UnityEngine::Playables::INotification,
        }
        fields {
            pub _id_k__BackingField: crate::UnityEngine::PropertyName,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_id() -> crate::UnityEngine::PropertyName;
        }
    }
}
