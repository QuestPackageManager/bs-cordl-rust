use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BloomPrePassBackgroundColorsGradientTintColorWithLightIds")]
cordl_type! {
    #[il2cpp("", "BloomPrePassBackgroundColorsGradientTintColorWithLightIds", feature = "BloomPrePassBackgroundColorsGradientTintColorWithLightIds")]
    class BloomPrePassBackgroundColorsGradientTintColorWithLightIds: crate::GlobalNamespace::LightWithIdMonoBehaviour, marker = UnityObject {
        fields {
            pub _bloomPrePassBackgroundColorsGradient: __il::Gc<crate::GlobalNamespace::BloomPrePassBackgroundColorsGradient>,
        }
        methods {
            virtual(11) fn ColorWasSet(color: crate::UnityEngine::Color);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
