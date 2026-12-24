use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_DirectionalLightWithId")]
cordl_type! {
    #[il2cpp("", "DirectionalLightWithId", feature = "DirectionalLightWithId")]
    class DirectionalLightWithId: crate::GlobalNamespace::LightWithIdMonoBehaviour, marker = UnityObject {
        fields {
            pub _light: __il::Gc<crate::GlobalNamespace::DirectionalLight>,
            pub _intensity: f32,
            pub _minIntensity: f32,
        }
        methods {
            virtual(11) fn ColorWasSet(color: crate::UnityEngine::Color);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
