use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Sampling+SobolData")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Sampling", "SobolData", feature = "UnityEngine+Rendering+Sampling+SobolData")]
    class SobolData: __il::Il2CppObject {
        consts {
            SobolDims: u32 = 1024u32;
            SobolSize: u32 = 52u32;
        }
    }
}
