use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+AutoUnwrapSettings")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder", "AutoUnwrapSettings", feature = "UnityEngine+ProBuilder+AutoUnwrapSettings")]
    struct AutoUnwrapSettings {
        fields {
            pub m_UseWorldSpace: bool,
            pub m_FlipU: bool,
            pub m_FlipV: bool,
            pub m_SwapUV: bool,
            pub m_Fill: crate::UnityEngine::ProBuilder::AutoUnwrapSettings_Fill,
            pub m_Scale: crate::UnityEngine::Vector2,
            pub m_Offset: crate::UnityEngine::Vector2,
            pub m_Rotation: f32,
            pub m_Anchor: crate::UnityEngine::ProBuilder::AutoUnwrapSettings_Anchor,
        }
        types {
            #[cfg(feature = "UnityEngine+ProBuilder+AutoUnwrapSettings+Anchor")]
            pub Anchor = crate::UnityEngine::ProBuilder::AutoUnwrapSettings_Anchor;
            #[cfg(feature = "UnityEngine+ProBuilder+AutoUnwrapSettings+Fill")]
            pub Fill = crate::UnityEngine::ProBuilder::AutoUnwrapSettings_Fill;
        }
        methods {
            inst fn Reset();
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(unwrapSettings: crate::UnityEngine::ProBuilder::AutoUnwrapSettings) = ".ctor";
            inst fn get_anchor() -> crate::UnityEngine::ProBuilder::AutoUnwrapSettings_Anchor;
            static fn get_defaultAutoUnwrapSettings() -> crate::UnityEngine::ProBuilder::AutoUnwrapSettings;
            inst fn get_fill() -> crate::UnityEngine::ProBuilder::AutoUnwrapSettings_Fill;
            static fn get_fit() -> crate::UnityEngine::ProBuilder::AutoUnwrapSettings;
            inst fn get_flipU() -> bool;
            inst fn get_flipV() -> bool;
            inst fn get_offset() -> crate::UnityEngine::Vector2;
            inst fn get_rotation() -> f32;
            inst fn get_scale() -> crate::UnityEngine::Vector2;
            static fn get_stretch() -> crate::UnityEngine::ProBuilder::AutoUnwrapSettings;
            inst fn get_swapUV() -> bool;
            static fn get_tile() -> crate::UnityEngine::ProBuilder::AutoUnwrapSettings;
            inst fn get_useWorldSpace() -> bool;
            inst fn set_anchor(value: crate::UnityEngine::ProBuilder::AutoUnwrapSettings_Anchor);
            inst fn set_fill(value: crate::UnityEngine::ProBuilder::AutoUnwrapSettings_Fill);
            inst fn set_flipU(value: bool);
            inst fn set_flipV(value: bool);
            inst fn set_offset(value: crate::UnityEngine::Vector2);
            inst fn set_rotation(value: f32);
            inst fn set_scale(value: crate::UnityEngine::Vector2);
            inst fn set_swapUV(value: bool);
            inst fn set_useWorldSpace(value: bool);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+AutoUnwrapSettings+Anchor")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder", "AutoUnwrapSettings/Anchor")]
    enum AutoUnwrapSettings_Anchor: i32 {
        LowerCenter = 7i32,
        LowerLeft = 6i32,
        LowerRight = 8i32,
        MiddleCenter = 4i32,
        MiddleLeft = 3i32,
        MiddleRight = 5i32,
        None = 9i32,
        UpperCenter = 1i32,
        UpperLeft = 0i32,
        UpperRight = 2i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+AutoUnwrapSettings+Fill")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder", "AutoUnwrapSettings/Fill")]
    enum AutoUnwrapSettings_Fill: i32 {
        Fit = 0i32,
        Stretch = 2i32,
        Tile = 1i32,
    }
}
