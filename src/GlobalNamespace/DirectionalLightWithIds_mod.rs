use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_DirectionalLightWithIds")]
cordl_type! {
    #[il2cpp("", "DirectionalLightWithIds", feature = "DirectionalLightWithIds")]
    class DirectionalLightWithIds: crate::GlobalNamespace::RuntimeLightWithIds, marker = UnityObject {
        fields {
            pub _directionalLight: __il::Gc<crate::GlobalNamespace::DirectionalLight>,
            pub _setIntensityOnly: bool,
            pub _defaultColor: crate::UnityEngine::Color,
        }
        methods {
            virtual(8) fn ColorWasSet(color: crate::UnityEngine::Color);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
