use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+GPUDrivenPackedMaterialData")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "GPUDrivenPackedMaterialData", feature = "UnityEngine+Rendering+GPUDrivenPackedMaterialData")]
    struct GPUDrivenPackedMaterialData {
        fields {
            pub data: u32,
        }
        methods {
            inst fn Equals(other: crate::UnityEngine::Rendering::GPUDrivenPackedMaterialData) -> bool;
            inst fn _ctor() = ".ctor";
            inst fn get_hasTessellation() -> bool;
            inst fn get_isMotionVectorsPassEnabled() -> bool;
            inst fn get_isTransparent() -> bool;
            inst fn get_supportsCrossFade() -> bool;
        }
    }
}
