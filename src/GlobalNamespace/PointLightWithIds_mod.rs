use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PointLightWithIds")]
cordl_type! {
    #[il2cpp("", "PointLightWithIds", feature = "PointLightWithIds")]
    class PointLightWithIds: crate::GlobalNamespace::RuntimeLightWithIds, marker = UnityObject {
        fields {
            pub _pointLight: __il::Gc<crate::GlobalNamespace::PointLight>,
        }
        methods {
            virtual(8) fn ColorWasSet(color: crate::UnityEngine::Color);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
