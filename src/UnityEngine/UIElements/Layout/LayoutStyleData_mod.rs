use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Layout+LayoutStyleData")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.Layout", "LayoutStyleData", feature = "UnityEngine+UIElements+Layout+LayoutStyleData")]
    struct LayoutStyleData {
        fields {
            pub Direction: crate::UnityEngine::UIElements::Layout::LayoutDirection,
            pub FlexDirection: crate::UnityEngine::UIElements::Layout::LayoutFlexDirection,
            pub JustifyContent: crate::UnityEngine::UIElements::Layout::LayoutJustify,
            pub AlignContent: crate::UnityEngine::UIElements::Layout::LayoutAlign,
            pub AlignItems: crate::UnityEngine::UIElements::Layout::LayoutAlign,
            pub AlignSelf: crate::UnityEngine::UIElements::Layout::LayoutAlign,
            pub PositionType: crate::UnityEngine::UIElements::Layout::LayoutPositionType,
            pub AspectRatio: f32,
            pub FlexWrap: crate::UnityEngine::UIElements::Layout::LayoutWrap,
            pub Overflow: crate::UnityEngine::UIElements::Layout::LayoutOverflow,
            pub Display: crate::UnityEngine::UIElements::Layout::LayoutDisplay,
            pub FlexGrow: f32,
            pub FlexShrink: f32,
            pub FlexBasis: crate::UnityEngine::UIElements::Layout::LayoutValue,
            pub border: crate::UnityEngine::UIElements::Layout::FixedBuffer9_1<crate::UnityEngine::UIElements::Layout::LayoutValue>,
            pub position: crate::UnityEngine::UIElements::Layout::FixedBuffer9_1<crate::UnityEngine::UIElements::Layout::LayoutValue>,
            pub margin: crate::UnityEngine::UIElements::Layout::FixedBuffer9_1<crate::UnityEngine::UIElements::Layout::LayoutValue>,
            pub padding: crate::UnityEngine::UIElements::Layout::FixedBuffer9_1<crate::UnityEngine::UIElements::Layout::LayoutValue>,
            pub maxDimensions: crate::UnityEngine::UIElements::Layout::FixedBuffer2_1<crate::UnityEngine::UIElements::Layout::LayoutValue>,
            pub minDimensions: crate::UnityEngine::UIElements::Layout::FixedBuffer2_1<crate::UnityEngine::UIElements::Layout::LayoutValue>,
            pub dimensions: crate::UnityEngine::UIElements::Layout::FixedBuffer2_1<crate::UnityEngine::UIElements::Layout::LayoutValue>,
        }
    }
}
