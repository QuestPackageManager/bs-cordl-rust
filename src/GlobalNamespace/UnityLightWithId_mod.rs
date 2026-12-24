use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityLightWithId")]
cordl_type! {
    #[il2cpp("", "UnityLightWithId", feature = "UnityLightWithId")]
    class UnityLightWithId: crate::GlobalNamespace::LightWithIdMonoBehaviour, marker = UnityObject {
        fields {
            pub _light: __il::Gc<crate::UnityEngine::Light>,
            pub _intensity: f32,
            pub _minAlpha: f32,
        }
        methods {
            virtual(11) fn ColorWasSet(color: crate::UnityEngine::Color);
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_color() -> crate::UnityEngine::Color;
        }
    }
}
