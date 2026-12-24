use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BloomPrePassLightsUpdateSystem")]
cordl_type! {
    #[il2cpp("", "BloomPrePassLightsUpdateSystem", feature = "BloomPrePassLightsUpdateSystem")]
    class BloomPrePassLightsUpdateSystem: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        methods {
            inst fn LateUpdate();
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
