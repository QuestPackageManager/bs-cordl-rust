use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TMPro+VertexGradient")]
cordl_type! {
    #[il2cpp("TMPro", "VertexGradient", feature = "TMPro+VertexGradient")]
    struct VertexGradient {
        fields {
            pub topLeft: crate::UnityEngine::Color,
            pub topRight: crate::UnityEngine::Color,
            pub bottomLeft: crate::UnityEngine::Color,
            pub bottomRight: crate::UnityEngine::Color,
        }
        methods {
            inst fn _ctor_Color0(color: crate::UnityEngine::Color) = ".ctor";
            inst fn _ctor_Color_Color_Color1(color0: crate::UnityEngine::Color, color1: crate::UnityEngine::Color, color2: crate::UnityEngine::Color, color3: crate::UnityEngine::Color) = ".ctor";
        }
    }
}
