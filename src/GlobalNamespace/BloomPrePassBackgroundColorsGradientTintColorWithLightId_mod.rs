use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BloomPrePassBackgroundColorsGradientTintColorWithLightId")]
cordl_type! {
    #[il2cpp("", "BloomPrePassBackgroundColorsGradientTintColorWithLightId", feature = "BloomPrePassBackgroundColorsGradientTintColorWithLightId")]
    class BloomPrePassBackgroundColorsGradientTintColorWithLightId: crate::GlobalNamespace::RuntimeLightWithIds, marker = UnityObject {
        fields {
            pub _bloomPrePassBackgroundColorsGradient: __il::Gc<crate::GlobalNamespace::BloomPrePassBackgroundColorsGradient>,
            pub _useGrayscale: bool,
            pub grayscaleFactor: f32,
        }
        methods {
            virtual(8) fn ColorWasSet(color: crate::UnityEngine::Color);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
