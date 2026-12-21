use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Layout+LayoutState")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.Layout", "LayoutState", feature = "UnityEngine+UIElements+Layout+LayoutState")]
    struct LayoutState {
        fields {
            pub measureFunctionCallback: crate::System::IntPtr,
            pub baselineFunctionCallback: crate::System::IntPtr,
            pub unusedExceptionPointer: crate::System::IntPtr,
            pub depth: u32,
            pub currentGenerationCount: u32,
            pub error: bool,
        }
        methods {
            static fn get_Default() -> crate::UnityEngine::UIElements::Layout::LayoutState;
        }
    }
}
