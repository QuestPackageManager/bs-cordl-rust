use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Layout+LayoutCacheData")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.Layout", "LayoutCacheData", feature = "UnityEngine+UIElements+Layout+LayoutCacheData")]
    struct LayoutCacheData {
        fields {
            pub NextCachedMeasurementsIndex: u32,
            pub cachedMeasurements: crate::UnityEngine::UIElements::Layout::FixedBuffer16_1<crate::UnityEngine::UIElements::Layout::LayoutCachedMeasurement>,
            pub CachedLayout: crate::UnityEngine::UIElements::Layout::LayoutCachedMeasurement,
        }
    }
}
