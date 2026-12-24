use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BloomPrePassBackgroundLightWithId")]
cordl_type! {
    #[il2cpp("", "BloomPrePassBackgroundLightWithId", feature = "BloomPrePassBackgroundLightWithId")]
    class BloomPrePassBackgroundLightWithId: crate::GlobalNamespace::LightWithIdMonoBehaviour, marker = UnityObject {
        fields {
            pub _bloomPrePassBackgroundColor: __il::Gc<crate::GlobalNamespace::BloomPrePassBackgroundColor>,
        }
        methods {
            virtual(11) fn ColorWasSet(newColor: crate::UnityEngine::Color);
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_color() -> crate::UnityEngine::Color;
        }
    }
}
