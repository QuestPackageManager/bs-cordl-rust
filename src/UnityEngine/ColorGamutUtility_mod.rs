use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ColorGamutUtility")]
cordl_type! {
    #[il2cpp("UnityEngine", "ColorGamutUtility", feature = "UnityEngine+ColorGamutUtility")]
    class ColorGamutUtility: __il::Il2CppObject {
        methods {
            static fn GetColorPrimaries(gamut: crate::UnityEngine::ColorGamut) -> crate::UnityEngine::ColorPrimaries;
            static fn GetTransferFunction(gamut: crate::UnityEngine::ColorGamut) -> crate::UnityEngine::TransferFunction;
            static fn GetWhitePoint(gamut: crate::UnityEngine::ColorGamut) -> crate::UnityEngine::WhitePoint;
        }
    }
}
