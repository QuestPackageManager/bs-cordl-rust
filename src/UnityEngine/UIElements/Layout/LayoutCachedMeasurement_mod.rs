use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Layout+LayoutCachedMeasurement")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.Layout", "LayoutCachedMeasurement", feature = "UnityEngine+UIElements+Layout+LayoutCachedMeasurement")]
    struct LayoutCachedMeasurement {
        fields {
            pub AvailableWidth: f32,
            pub AvailableHeight: f32,
            pub ParentWidth: f32,
            pub ParentHeight: f32,
            pub WidthMeasureMode: crate::UnityEngine::UIElements::Layout::LayoutMeasureMode,
            pub HeightMeasureMode: crate::UnityEngine::UIElements::Layout::LayoutMeasureMode,
            pub ComputedWidth: f32,
            pub ComputedHeight: f32,
            pub m_NextMeasurementCachePtr: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn get_NextMeasurementCache() -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
