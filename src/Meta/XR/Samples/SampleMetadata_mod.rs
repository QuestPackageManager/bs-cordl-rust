use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+Samples+SampleMetadata")]
cordl_type! {
    #[il2cpp("Meta.XR.Samples", "SampleMetadata", feature = "Meta+XR+Samples+SampleMetadata")]
    class SampleMetadata: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _timestampOpen: f32,
        }
        methods {
            inst fn Awake();
            ctor fn New();
            inst fn OnDestroy();
            inst fn OnEditorShutdown();
            inst fn SendEvent(eventType: i32);
            inst fn Start();
            inst fn _ctor() = ".ctor";
        }
    }
}
