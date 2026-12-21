use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LayerMasks")]
cordl_type! {
    #[il2cpp("", "LayerMasks", feature = "LayerMasks")]
    class LayerMasks: __il::Il2CppObject {
        methods {
            static fn GetLayer(layerName: __il::Gc<__il::Il2CppString>) -> i32;
            static fn GetLayerMask_Il2CppString0(layerName: __il::Gc<__il::Il2CppString>) -> crate::UnityEngine::LayerMask = "GetLayerMask";
            static fn GetLayerMask_i32_1(layerNum: i32) -> crate::UnityEngine::LayerMask = "GetLayerMask";
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
