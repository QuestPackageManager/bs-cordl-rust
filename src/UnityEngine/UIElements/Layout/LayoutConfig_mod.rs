use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Layout+LayoutConfig")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.Layout", "LayoutConfig", feature = "UnityEngine+UIElements+Layout+LayoutConfig")]
    struct LayoutConfig {
        fields {
            pub m_Access: crate::UnityEngine::UIElements::Layout::LayoutDataAccess,
            pub m_Handle: crate::UnityEngine::UIElements::Layout::LayoutHandle,
        }
        methods {
            inst fn _ctor(access: crate::UnityEngine::UIElements::Layout::LayoutDataAccess, handle: crate::UnityEngine::UIElements::Layout::LayoutHandle) = ".ctor";
            inst fn get_Baseline() -> __il::Gc<crate::UnityEngine::UIElements::Layout::LayoutBaselineFunction>;
            inst fn get_Handle() -> crate::UnityEngine::UIElements::Layout::LayoutHandle;
            inst fn get_Measure() -> __il::Gc<crate::UnityEngine::UIElements::Layout::LayoutMeasureFunction>;
            inst fn get_PointScaleFactor() -> f32 as __il::ByRefMut<f32>;
            static fn get_Undefined() -> crate::UnityEngine::UIElements::Layout::LayoutConfig;
            inst fn set_Measure(value: __il::Gc<crate::UnityEngine::UIElements::Layout::LayoutMeasureFunction>);
        }
    }
}
