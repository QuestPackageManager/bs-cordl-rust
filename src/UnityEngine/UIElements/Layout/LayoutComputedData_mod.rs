use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Layout+LayoutComputedData")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.Layout", "LayoutComputedData", feature = "UnityEngine+UIElements+Layout+LayoutComputedData")]
    struct LayoutComputedData {
        fields {
            pub Position: crate::UnityEngine::UIElements::Layout::LayoutComputedData__Position_e__FixedBuffer,
            pub Dimensions: crate::UnityEngine::UIElements::Layout::LayoutComputedData__Dimensions_e__FixedBuffer,
            pub Margin: crate::UnityEngine::UIElements::Layout::LayoutComputedData__Margin_e__FixedBuffer,
            pub Border: crate::UnityEngine::UIElements::Layout::LayoutComputedData__Border_e__FixedBuffer,
            pub Padding: crate::UnityEngine::UIElements::Layout::LayoutComputedData__Padding_e__FixedBuffer,
            pub Direction: crate::UnityEngine::UIElements::Layout::LayoutDirection,
            pub ComputedFlexBasisGeneration: u32,
            pub ComputedFlexBasis: f32,
            pub HadOverflow: bool,
            pub GenerationCount: u32,
            pub LastParentDirection: crate::UnityEngine::UIElements::Layout::LayoutDirection,
            pub LastPointScaleFactor: f32,
            pub MeasuredDimensions: crate::UnityEngine::UIElements::Layout::LayoutComputedData__MeasuredDimensions_e__FixedBuffer,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+Layout+LayoutComputedData+_Border_e__FixedBuffer")]
            pub _Border_e__FixedBuffer = crate::UnityEngine::UIElements::Layout::LayoutComputedData__Border_e__FixedBuffer;
            #[cfg(feature = "UnityEngine+UIElements+Layout+LayoutComputedData+_Dimensions_e__FixedBuffer")]
            pub _Dimensions_e__FixedBuffer = crate::UnityEngine::UIElements::Layout::LayoutComputedData__Dimensions_e__FixedBuffer;
            #[cfg(feature = "UnityEngine+UIElements+Layout+LayoutComputedData+_Margin_e__FixedBuffer")]
            pub _Margin_e__FixedBuffer = crate::UnityEngine::UIElements::Layout::LayoutComputedData__Margin_e__FixedBuffer;
            #[cfg(feature = "UnityEngine+UIElements+Layout+LayoutComputedData+_MeasuredDimensions_e__FixedBuffer")]
            pub _MeasuredDimensions_e__FixedBuffer = crate::UnityEngine::UIElements::Layout::LayoutComputedData__MeasuredDimensions_e__FixedBuffer;
            #[cfg(feature = "UnityEngine+UIElements+Layout+LayoutComputedData+_Padding_e__FixedBuffer")]
            pub _Padding_e__FixedBuffer = crate::UnityEngine::UIElements::Layout::LayoutComputedData__Padding_e__FixedBuffer;
            #[cfg(feature = "UnityEngine+UIElements+Layout+LayoutComputedData+_Position_e__FixedBuffer")]
            pub _Position_e__FixedBuffer = crate::UnityEngine::UIElements::Layout::LayoutComputedData__Position_e__FixedBuffer;
        }
        methods {
            inst fn get_BorderBuffer() -> __il::Gc<__il::Il2CppObject>;
            static fn get_Default() -> crate::UnityEngine::UIElements::Layout::LayoutComputedData;
            inst fn get_MarginBuffer() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_PaddingBuffer() -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+UIElements+Layout+LayoutComputedData+_Border_e__FixedBuffer"
)]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.Layout", "LayoutComputedData/<Border>e__FixedBuffer", feature = "UnityEngine+UIElements+Layout+LayoutComputedData+_Border_e__FixedBuffer")]
    struct LayoutComputedData__Border_e__FixedBuffer, default = zeroed {
        fields {
            pub FixedElementField: f32,
            __cordl_padding: crate::__cordl::Padding<20, u8>,
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+UIElements+Layout+LayoutComputedData+_Dimensions_e__FixedBuffer"
)]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.Layout", "LayoutComputedData/<Dimensions>e__FixedBuffer", feature = "UnityEngine+UIElements+Layout+LayoutComputedData+_Dimensions_e__FixedBuffer")]
    struct LayoutComputedData__Dimensions_e__FixedBuffer, default = zeroed {
        fields {
            pub FixedElementField: f32,
            __cordl_padding: crate::__cordl::Padding<4, u8>,
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+UIElements+Layout+LayoutComputedData+_Margin_e__FixedBuffer"
)]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.Layout", "LayoutComputedData/<Margin>e__FixedBuffer", feature = "UnityEngine+UIElements+Layout+LayoutComputedData+_Margin_e__FixedBuffer")]
    struct LayoutComputedData__Margin_e__FixedBuffer, default = zeroed {
        fields {
            pub FixedElementField: f32,
            __cordl_padding: crate::__cordl::Padding<20, u8>,
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+UIElements+Layout+LayoutComputedData+_MeasuredDimensions_e__FixedBuffer"
)]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.Layout", "LayoutComputedData/<MeasuredDimensions>e__FixedBuffer", feature = "UnityEngine+UIElements+Layout+LayoutComputedData+_MeasuredDimensions_e__FixedBuffer")]
    struct LayoutComputedData__MeasuredDimensions_e__FixedBuffer, default = zeroed {
        fields {
            pub FixedElementField: f32,
            __cordl_padding: crate::__cordl::Padding<4, u8>,
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+UIElements+Layout+LayoutComputedData+_Padding_e__FixedBuffer"
)]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.Layout", "LayoutComputedData/<Padding>e__FixedBuffer", feature = "UnityEngine+UIElements+Layout+LayoutComputedData+_Padding_e__FixedBuffer")]
    struct LayoutComputedData__Padding_e__FixedBuffer, default = zeroed {
        fields {
            pub FixedElementField: f32,
            __cordl_padding: crate::__cordl::Padding<20, u8>,
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+UIElements+Layout+LayoutComputedData+_Position_e__FixedBuffer"
)]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.Layout", "LayoutComputedData/<Position>e__FixedBuffer", feature = "UnityEngine+UIElements+Layout+LayoutComputedData+_Position_e__FixedBuffer")]
    struct LayoutComputedData__Position_e__FixedBuffer, default = zeroed {
        fields {
            pub FixedElementField: f32,
            __cordl_padding: crate::__cordl::Padding<12, u8>,
        }
    }
}
