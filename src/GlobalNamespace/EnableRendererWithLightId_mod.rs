use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_EnableRendererWithLightId")]
cordl_type! {
    #[il2cpp("", "EnableRendererWithLightId", feature = "EnableRendererWithLightId")]
    class EnableRendererWithLightId: crate::GlobalNamespace::LightWithIdMonoBehaviour, marker = UnityObject {
        fields {
            pub _renderer: __il::Gc<crate::UnityEngine::Renderer>,
            pub _hideAlphaRangeMin: f32,
            pub _hideAlphaRangeMax: f32,
        }
        methods {
            virtual(11) fn ColorWasSet(color: crate::UnityEngine::Color);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
