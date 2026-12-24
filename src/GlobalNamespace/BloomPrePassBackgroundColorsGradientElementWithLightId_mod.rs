use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BloomPrePassBackgroundColorsGradientElementWithLightId")]
cordl_type! {
    #[il2cpp("", "BloomPrePassBackgroundColorsGradientElementWithLightId", feature = "BloomPrePassBackgroundColorsGradientElementWithLightId")]
    class BloomPrePassBackgroundColorsGradientElementWithLightId: crate::GlobalNamespace::LightWithIdMonoBehaviour, marker = UnityObject {
        fields {
            pub _bloomPrePassBackgroundColorsGradient: __il::Gc<crate::GlobalNamespace::BloomPrePassBackgroundColorsGradient>,
            pub _elements: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::BloomPrePassBackgroundColorsGradientElementWithLightId_Elements>>>,
        }
        types {
            #[cfg(feature = "BloomPrePassBackgroundColorsGradientElementWithLightId+Elements")]
            pub Elements = crate::GlobalNamespace::BloomPrePassBackgroundColorsGradientElementWithLightId_Elements;
        }
        methods {
            virtual(11) fn ColorWasSet(color: crate::UnityEngine::Color);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_BloomPrePassBackgroundColorsGradientElementWithLightId+Elements")]
cordl_type! {
    #[il2cpp("", "BloomPrePassBackgroundColorsGradientElementWithLightId/Elements", feature = "BloomPrePassBackgroundColorsGradientElementWithLightId+Elements")]
    class BloomPrePassBackgroundColorsGradientElementWithLightId_Elements: __il::Il2CppObject {
        fields {
            pub elementNumber: i32,
            pub intensity: f32,
            pub minIntensity: f32,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
