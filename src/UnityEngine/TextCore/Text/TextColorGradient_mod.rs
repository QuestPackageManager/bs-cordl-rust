use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+TextCore+Text+TextColorGradient")]
cordl_type! {
    #[il2cpp("UnityEngine.TextCore.Text", "TextColorGradient", feature = "UnityEngine+TextCore+Text+TextColorGradient")]
    class TextColorGradient: crate::UnityEngine::ScriptableObject {
        fields {
            pub colorMode: crate::UnityEngine::TextCore::Text::ColorGradientMode,
            pub topLeft: crate::UnityEngine::Color,
            pub topRight: crate::UnityEngine::Color,
            pub bottomLeft: crate::UnityEngine::Color,
            pub bottomRight: crate::UnityEngine::Color,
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
