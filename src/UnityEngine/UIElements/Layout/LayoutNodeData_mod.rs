use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Layout+LayoutNodeData")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.Layout", "LayoutNodeData", feature = "UnityEngine+UIElements+Layout+LayoutNodeData")]
    struct LayoutNodeData {
        fields {
            pub ResolvedDimensions: crate::UnityEngine::UIElements::Layout::FixedBuffer2_1<crate::UnityEngine::UIElements::Layout::LayoutValue>,
            pub TargetSize: f32,
            pub ManagedOwnerIndex: i32,
            pub LineIndex: i32,
            pub Config: crate::UnityEngine::UIElements::Layout::LayoutHandle,
            pub Parent: crate::UnityEngine::UIElements::Layout::LayoutHandle,
            pub NextChild: crate::UnityEngine::UIElements::Layout::LayoutHandle,
            pub Children: crate::UnityEngine::UIElements::Layout::LayoutList_1<crate::UnityEngine::UIElements::Layout::LayoutHandle>,
            pub Status: crate::UnityEngine::UIElements::Layout::LayoutNodeData_FlexStatus,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+Layout+LayoutNodeData+FlexStatus")]
            pub FlexStatus = crate::UnityEngine::UIElements::Layout::LayoutNodeData_FlexStatus;
        }
        methods {
            inst fn get_HasNewLayout() -> bool;
            inst fn get_IsDirty() -> bool;
            inst fn get_UsesMeasure() -> bool;
            inst fn set_HasNewLayout(value: bool);
            inst fn set_IsDirty(value: bool);
            inst fn set_UsesBaseline(value: bool);
            inst fn set_UsesMeasure(value: bool);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Layout+LayoutNodeData+FlexStatus")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.Layout", "LayoutNodeData/FlexStatus")]
    enum LayoutNodeData_FlexStatus: i32 {
        DependsOnParentSize = 64i32,
        Fixed = 8i32,
        HasNewLayout = 4i32,
        IsDirty = 1i32,
        MaxViolation = 32i32,
        MinViolation = 16i32,
        UsesBaseline = 256i32,
        UsesMeasure = 128i32,
    }
}
