use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+BatchDrawCommandType")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "BatchDrawCommandType")]
    enum BatchDrawCommandType: i32 {
        Direct = 0i32,
        Indirect = 1i32,
        Procedural = 2i32,
        ProceduralIndirect = 3i32,
    }
}
