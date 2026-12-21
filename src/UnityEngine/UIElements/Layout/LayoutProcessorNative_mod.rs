use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Layout+LayoutProcessorNative")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.Layout", "LayoutProcessorNative", feature = "UnityEngine+UIElements+Layout+LayoutProcessorNative")]
    class LayoutProcessorNative: __il::Il2CppObject {
        implements {
            crate::UnityEngine::UIElements::Layout::ILayoutProcessor,
        }
        fields {
            pub m_State: crate::UnityEngine::UIElements::Layout::LayoutState,
        }
        methods {
            ctor fn New();
            inst fn UnityEngine_UIElements_Layout_ILayoutProcessor_CalculateLayout(node: crate::UnityEngine::UIElements::Layout::LayoutNode, parentWidth: f32, parentHeight: f32, parentDirection: crate::UnityEngine::UIElements::Layout::LayoutDirection) = "UnityEngine.UIElements.Layout.ILayoutProcessor.CalculateLayout";
            inst fn _ctor() = ".ctor";
        }
    }
}
