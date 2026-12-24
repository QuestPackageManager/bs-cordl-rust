use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UI+CanvasScaler")]
cordl_type! {
    #[il2cpp("UnityEngine.UI", "CanvasScaler", feature = "UnityEngine+UI+CanvasScaler")]
    class CanvasScaler: crate::UnityEngine::EventSystems::UIBehaviour, marker = UnityObject {
        fields {
            pub m_UiScaleMode: crate::UnityEngine::UI::CanvasScaler_ScaleMode,
            pub m_ReferencePixelsPerUnit: f32,
            pub m_ScaleFactor: f32,
            pub m_ReferenceResolution: crate::UnityEngine::Vector2,
            pub m_ScreenMatchMode: crate::UnityEngine::UI::CanvasScaler_ScreenMatchMode,
            pub m_MatchWidthOrHeight: f32,
            pub m_PhysicalUnit: crate::UnityEngine::UI::CanvasScaler_Unit,
            pub m_FallbackScreenDPI: f32,
            pub m_DefaultSpriteDPI: f32,
            pub m_DynamicPixelsPerUnit: f32,
            pub m_Canvas: __il::Gc<crate::UnityEngine::Canvas>,
            pub m_PrevScaleFactor: f32,
            pub m_PrevReferencePixelsPerUnit: f32,
            pub m_PresetInfoIsWorld: bool,
        }
        consts {
            kLogBase: f32 = 2f32;
        }
        types {
            #[cfg(feature = "UnityEngine+UI+CanvasScaler+ScaleMode")]
            pub ScaleMode = crate::UnityEngine::UI::CanvasScaler_ScaleMode;
            #[cfg(feature = "UnityEngine+UI+CanvasScaler+ScreenMatchMode")]
            pub ScreenMatchMode = crate::UnityEngine::UI::CanvasScaler_ScreenMatchMode;
            #[cfg(feature = "UnityEngine+UI+CanvasScaler+Unit")]
            pub Unit = crate::UnityEngine::UI::CanvasScaler_Unit;
        }
        methods {
            inst fn Canvas_preWillRenderCanvases();
            virtual(17) fn Handle();
            virtual(21) fn HandleConstantPhysicalSize();
            virtual(19) fn HandleConstantPixelSize();
            virtual(20) fn HandleScaleWithScreenSize();
            virtual(18) fn HandleWorldCanvas();
            ctor fn New();
            virtual(7) fn OnDisable();
            virtual(5) fn OnEnable();
            inst fn SetReferencePixelsPerUnit(referencePixelsPerUnit: f32);
            inst fn SetScaleFactor(scaleFactor: f32);
            inst fn _ctor() = ".ctor";
            inst fn get_defaultSpriteDPI() -> f32;
            inst fn get_dynamicPixelsPerUnit() -> f32;
            inst fn get_fallbackScreenDPI() -> f32;
            inst fn get_matchWidthOrHeight() -> f32;
            inst fn get_physicalUnit() -> crate::UnityEngine::UI::CanvasScaler_Unit;
            inst fn get_referencePixelsPerUnit() -> f32;
            inst fn get_referenceResolution() -> crate::UnityEngine::Vector2;
            inst fn get_scaleFactor() -> f32;
            inst fn get_screenMatchMode() -> crate::UnityEngine::UI::CanvasScaler_ScreenMatchMode;
            inst fn get_uiScaleMode() -> crate::UnityEngine::UI::CanvasScaler_ScaleMode;
            inst fn set_defaultSpriteDPI(value: f32);
            inst fn set_dynamicPixelsPerUnit(value: f32);
            inst fn set_fallbackScreenDPI(value: f32);
            inst fn set_matchWidthOrHeight(value: f32);
            inst fn set_physicalUnit(value: crate::UnityEngine::UI::CanvasScaler_Unit);
            inst fn set_referencePixelsPerUnit(value: f32);
            inst fn set_referenceResolution(value: crate::UnityEngine::Vector2);
            inst fn set_scaleFactor(value: f32);
            inst fn set_screenMatchMode(value: crate::UnityEngine::UI::CanvasScaler_ScreenMatchMode);
            inst fn set_uiScaleMode(value: crate::UnityEngine::UI::CanvasScaler_ScaleMode);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UI+CanvasScaler+ScaleMode")]
cordl_type! {
    #[il2cpp("UnityEngine.UI", "CanvasScaler/ScaleMode")]
    enum CanvasScaler_ScaleMode: i32 {
        ConstantPhysicalSize = 2i32,
        ConstantPixelSize = 0i32,
        ScaleWithScreenSize = 1i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UI+CanvasScaler+ScreenMatchMode")]
cordl_type! {
    #[il2cpp("UnityEngine.UI", "CanvasScaler/ScreenMatchMode")]
    enum CanvasScaler_ScreenMatchMode: i32 {
        Expand = 1i32,
        MatchWidthOrHeight = 0i32,
        Shrink = 2i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UI+CanvasScaler+Unit")]
cordl_type! {
    #[il2cpp("UnityEngine.UI", "CanvasScaler/Unit")]
    enum CanvasScaler_Unit: i32 {
        Centimeters = 0i32,
        Inches = 2i32,
        Millimeters = 1i32,
        Picas = 4i32,
        Points = 3i32,
    }
}
