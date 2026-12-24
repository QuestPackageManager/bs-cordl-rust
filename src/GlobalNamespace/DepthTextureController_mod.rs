use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_DepthTextureController")]
cordl_type! {
    #[il2cpp("", "DepthTextureController", feature = "DepthTextureController")]
    class DepthTextureController: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        consts {
            kDepthTextureEnabledKeyword: &'static str = "DEPTH_TEXTURE_ENABLED";
        }
        methods {
            inst fn Init(settingsManager: __il::Gc<crate::GlobalNamespace::SettingsManager>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
