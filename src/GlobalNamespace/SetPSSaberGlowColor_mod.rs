use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SetPSSaberGlowColor")]
cordl_type! {
    #[il2cpp("", "SetPSSaberGlowColor", feature = "SetPSSaberGlowColor")]
    class SetPSSaberGlowColor: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _saber: __il::Gc<crate::GlobalNamespace::SaberTypeObject>,
            pub _colorManager: __il::Gc<crate::GlobalNamespace::ColorManager>,
            pub _particleSystem: __il::Gc<crate::UnityEngine::ParticleSystem>,
        }
        methods {
            ctor fn New();
            inst fn Start();
            inst fn _ctor() = ".ctor";
        }
    }
}
