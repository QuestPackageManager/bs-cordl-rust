use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Layout+LayoutConfigData")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.Layout", "LayoutConfigData", feature = "UnityEngine+UIElements+Layout+LayoutConfigData")]
    struct LayoutConfigData {
        fields {
            pub PointScaleFactor: f32,
            pub ManagedMeasureFunctionIndex: i32,
            pub ManagedBaselineFunctionIndex: i32,
            pub ShouldLog: bool,
        }
        methods {
            static fn get_Default() -> crate::UnityEngine::UIElements::Layout::LayoutConfigData;
        }
    }
}
