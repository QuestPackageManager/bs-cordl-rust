use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ApplicationMemoryUsageChange")]
cordl_type! {
    #[il2cpp("UnityEngine", "ApplicationMemoryUsageChange", feature = "UnityEngine+ApplicationMemoryUsageChange")]
    struct ApplicationMemoryUsageChange {
        fields {
            pub _memoryUsage_k__BackingField: crate::UnityEngine::ApplicationMemoryUsage,
        }
        methods {
            inst fn _ctor(usage: crate::UnityEngine::ApplicationMemoryUsage) = ".ctor";
            inst fn set_memoryUsage(value: crate::UnityEngine::ApplicationMemoryUsage);
        }
    }
}
