use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TMPro+TMP_ColorGradient")]
cordl_type! {
    #[il2cpp("TMPro", "TMP_ColorGradient", feature = "TMPro+TMP_ColorGradient")]
    class TMP_ColorGradient: crate::UnityEngine::ScriptableObject, marker = UnityObject {
        fields {
            pub colorMode: crate::TMPro::ColorMode,
            pub topLeft: crate::UnityEngine::Color,
            pub topRight: crate::UnityEngine::Color,
            pub bottomLeft: crate::UnityEngine::Color,
            pub bottomRight: crate::UnityEngine::Color,
        }
        consts {
            k_DefaultColorMode: crate::TMPro::ColorMode = <crate::TMPro::ColorMode>::FourCornersGradient;
        }
        methods {
            ctor fn New_0();
            ctor fn New_Color1(color: crate::UnityEngine::Color);
            ctor fn New_Color_Color_Color_Color2(color0: crate::UnityEngine::Color, color1: crate::UnityEngine::Color, color2: crate::UnityEngine::Color, color3: crate::UnityEngine::Color);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Color1(color: crate::UnityEngine::Color) = ".ctor";
            inst fn _ctor_Color_Color_Color_Color2(color0: crate::UnityEngine::Color, color1: crate::UnityEngine::Color, color2: crate::UnityEngine::Color, color3: crate::UnityEngine::Color) = ".ctor";
        }
    }
}
