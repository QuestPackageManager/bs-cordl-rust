use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PerformanceVisualizer")]
cordl_type! {
    #[il2cpp("", "PerformanceVisualizer", feature = "PerformanceVisualizer")]
    class PerformanceVisualizer: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        methods {
            inst fn Initialize(mainCamera: __il::Gc<crate::UnityEngine::Camera>, enableFPSModule: bool, enableMemoryModule: bool);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
