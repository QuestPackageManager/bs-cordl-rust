use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SetBlocksBladeSaberGlowColor")]
cordl_type! {
    #[il2cpp("", "SetBlocksBladeSaberGlowColor", feature = "SetBlocksBladeSaberGlowColor")]
    class SetBlocksBladeSaberGlowColor: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _saber: __il::Gc<crate::GlobalNamespace::SaberTypeObject>,
            pub _colorManager: __il::Gc<crate::GlobalNamespace::ColorManager>,
            pub _blocksBlade: __il::Gc<crate::GlobalNamespace::BlocksBlade>,
        }
        methods {
            ctor fn New();
            inst fn Start();
            inst fn _ctor() = ".ctor";
        }
    }
}
