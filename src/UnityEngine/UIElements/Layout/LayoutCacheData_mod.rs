use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Layout+LayoutCacheData")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.Layout", "LayoutCacheData", feature = "UnityEngine+UIElements+Layout+LayoutCacheData")]
    struct LayoutCacheData {
        fields {
            pub CachedLayout: crate::UnityEngine::UIElements::Layout::LayoutCachedMeasurement,
        }
        methods {
            inst fn ClearCachedMeasurements_0() = "ClearCachedMeasurements";
            static fn ClearCachedMeasurements_Il2CppObject1(LayoutCacheData: __il::Gc<__il::Il2CppObject>) = "ClearCachedMeasurements";
            inst fn MeasurementCacheCount() -> i32;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
