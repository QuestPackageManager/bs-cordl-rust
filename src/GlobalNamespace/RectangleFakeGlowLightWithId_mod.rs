use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_RectangleFakeGlowLightWithId")]
cordl_type! {
    #[il2cpp("", "RectangleFakeGlowLightWithId", feature = "RectangleFakeGlowLightWithId")]
    class RectangleFakeGlowLightWithId: crate::GlobalNamespace::LightWithIdMonoBehaviour, fields_at = 0x3c, marker = UnityObject {
        fields {
            pub _minAlpha: f32,
            pub _alphaMul: f32,
            pub _rectangleFakeGlow: __il::Gc<crate::GlobalNamespace::RectangleFakeGlow>,
        }
        methods {
            virtual(11) fn ColorWasSet(color: crate::UnityEngine::Color);
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_color() -> crate::UnityEngine::Color;
        }
    }
}
