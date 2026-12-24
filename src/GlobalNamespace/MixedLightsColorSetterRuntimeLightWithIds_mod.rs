use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MixedLightsColorSetterRuntimeLightWithIds")]
cordl_type! {
    #[il2cpp("", "MixedLightsColorSetterRuntimeLightWithIds", feature = "MixedLightsColorSetterRuntimeLightWithIds")]
    class MixedLightsColorSetterRuntimeLightWithIds: crate::GlobalNamespace::RuntimeLightWithIds, marker = UnityObject {
        fields {
            pub _materialPropertyBlockColorSetter: __il::Gc<crate::GlobalNamespace::MaterialPropertyBlockColorSetter>,
            pub _lightMultiplier: f32,
        }
        methods {
            virtual(8) fn ColorWasSet(color: crate::UnityEngine::Color);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
