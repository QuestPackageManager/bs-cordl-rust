use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ColorSchemeView")]
cordl_type! {
    #[il2cpp("", "ColorSchemeView", feature = "ColorSchemeView")]
    class ColorSchemeView: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _saberAColorImage: __il::Gc<crate::UnityEngine::UI::Image>,
            pub _saberBColorImage: __il::Gc<crate::UnityEngine::UI::Image>,
            pub _environment0ColorImage: __il::Gc<crate::UnityEngine::UI::Image>,
            pub _environment1ColorImage: __il::Gc<crate::UnityEngine::UI::Image>,
            pub _environmentColor0BoostImage: __il::Gc<crate::UnityEngine::UI::Image>,
            pub _environmentColor1BoostImage: __il::Gc<crate::UnityEngine::UI::Image>,
            pub _obstacleColorImage: __il::Gc<crate::UnityEngine::UI::Image>,
        }
        methods {
            ctor fn New();
            inst fn SetColors(saberAColor: crate::UnityEngine::Color, saberBColor: crate::UnityEngine::Color, environment0Color: crate::UnityEngine::Color, environment1Color: crate::UnityEngine::Color, environmentColor0Boost: crate::UnityEngine::Color, environmentColor1Boost: crate::UnityEngine::Color, obstacleColor: crate::UnityEngine::Color);
            inst fn _ctor() = ".ctor";
        }
    }
}
