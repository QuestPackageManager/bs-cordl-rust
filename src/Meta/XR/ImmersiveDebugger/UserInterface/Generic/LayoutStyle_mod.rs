use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+ImmersiveDebugger+UserInterface+Generic+LayoutStyle")]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger.UserInterface.Generic", "LayoutStyle", feature = "Meta+XR+ImmersiveDebugger+UserInterface+Generic+LayoutStyle")]
    class LayoutStyle: crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Style, fields_at = 0x1c, marker = UnityObject {
        fields {
            pub flexDirection: crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::LayoutStyle_Direction,
            pub layout: crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::LayoutStyle_Layout,
            pub anchor: crate::UnityEngine::TextAnchor,
            pub pivot: crate::UnityEngine::TextAnchor,
            pub _cordl_size: crate::UnityEngine::Vector2,
            pub margin: crate::UnityEngine::Vector2,
            pub useBottomRightMargin: bool,
            pub bottomRightMargin: crate::UnityEngine::Vector2,
            pub spacing: f32,
            pub masks: bool,
            pub adaptHeight: bool,
            pub autoFitChildren: bool,
            pub isOverlayCanvas: bool,
        }
        types {
            #[cfg(feature = "Meta+XR+ImmersiveDebugger+UserInterface+Generic+LayoutStyle+Direction")]
            pub Direction = crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::LayoutStyle_Direction;
            #[cfg(feature = "Meta+XR+ImmersiveDebugger+UserInterface+Generic+LayoutStyle+Layout")]
            pub Layout = crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::LayoutStyle_Layout;
        }
        methods {
            ctor fn New();
            inst fn SetHeight(height: f32) -> bool;
            inst fn SetIndent(value: f32) -> bool;
            inst fn SetWidth(width: f32) -> bool;
            inst fn _ctor() = ".ctor";
            inst fn get_BottomMargin() -> f32;
            inst fn get_BottomRightMargin() -> crate::UnityEngine::Vector2;
            inst fn get_LeftMargin() -> f32;
            inst fn get_RightMargin() -> f32;
            inst fn get_TopLeftMargin() -> crate::UnityEngine::Vector2;
            inst fn get_TopMargin() -> f32;
        }
    }
}
#[cfg(
    feature = "cordl_class_Meta+XR+ImmersiveDebugger+UserInterface+Generic+LayoutStyle+Direction"
)]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger.UserInterface.Generic", "LayoutStyle/Direction")]
    enum LayoutStyle_Direction: i32 {
        Down = 2i32,
        Left = 0i32,
        Right = 1i32,
        Up = 3i32,
    }
}
#[cfg(feature = "cordl_class_Meta+XR+ImmersiveDebugger+UserInterface+Generic+LayoutStyle+Layout")]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger.UserInterface.Generic", "LayoutStyle/Layout")]
    enum LayoutStyle_Layout: i32 {
        Fill = 1i32,
        FillHorizontal = 2i32,
        FillVertical = 3i32,
        Fixed = 0i32,
    }
}
