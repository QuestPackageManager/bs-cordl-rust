use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+ProbeVolumeTextureMemoryBudget")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ProbeVolumeTextureMemoryBudget")]
    enum ProbeVolumeTextureMemoryBudget: i32 {
        MemoryBudgetHigh = 2048i32,
        MemoryBudgetLow = 512i32,
        MemoryBudgetMedium = 1024i32,
    }
}
