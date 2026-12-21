use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+ComputedTransitionProperty")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "ComputedTransitionProperty", feature = "UnityEngine+UIElements+ComputedTransitionProperty")]
    struct ComputedTransitionProperty {
        fields {
            pub id: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId,
            pub durationMs: i32,
            pub delayMs: i32,
            pub easingCurve: __il::Gc<crate::System::Func_2<f32, f32>>,
        }
    }
}
