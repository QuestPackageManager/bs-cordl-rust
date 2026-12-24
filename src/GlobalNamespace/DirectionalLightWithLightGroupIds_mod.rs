use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_DirectionalLightWithLightGroupIds")]
cordl_type! {
    #[il2cpp("", "DirectionalLightWithLightGroupIds", feature = "DirectionalLightWithLightGroupIds")]
    class DirectionalLightWithLightGroupIds: crate::GlobalNamespace::RuntimeLightWithLightGroupIds, marker = UnityObject {
        fields {
            pub _directionalLight: __il::Gc<crate::GlobalNamespace::DirectionalLight>,
        }
        methods {
            virtual(8) fn ColorWasSet(color: crate::UnityEngine::Color);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
