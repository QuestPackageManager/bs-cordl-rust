use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+BatchLayer")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "BatchLayer", feature = "UnityEngine+Rendering+BatchLayer")]
    class BatchLayer: __il::Il2CppObject {
        consts {
            InstanceCullingDirect: u8 = 29u8;
            InstanceCullingDirectMask: u32 = 536870912u32;
            InstanceCullingIndirect: u8 = 28u8;
            InstanceCullingIndirectMask: u32 = 268435456u32;
            InstanceCullingMask: u32 = 805306368u32;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
