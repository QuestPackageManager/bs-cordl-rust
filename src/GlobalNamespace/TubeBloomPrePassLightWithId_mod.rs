use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TubeBloomPrePassLightWithId")]
cordl_type! {
    #[il2cpp("", "TubeBloomPrePassLightWithId", feature = "TubeBloomPrePassLightWithId")]
    class TubeBloomPrePassLightWithId: crate::GlobalNamespace::LightWithIdMonoBehaviour, marker = UnityObject {
        fields {
            pub _tubeBloomPrePassLight: __il::Gc<crate::GlobalNamespace::TubeBloomPrePassLight>,
            pub _setOnlyOnce: bool,
            pub _setColorOnly: bool,
        }
        methods {
            virtual(11) fn ColorWasSet(color: crate::UnityEngine::Color);
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_color() -> crate::UnityEngine::Color;
        }
    }
}
