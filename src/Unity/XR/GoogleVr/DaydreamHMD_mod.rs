use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+XR+GoogleVr+DaydreamHMD")]
cordl_type! {
    #[il2cpp("Unity.XR.GoogleVr", "DaydreamHMD", feature = "Unity+XR+GoogleVr+DaydreamHMD")]
    class DaydreamHMD: crate::UnityEngine::InputSystem::XR::XRHMD {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
