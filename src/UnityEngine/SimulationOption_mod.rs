use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+SimulationOption")]
cordl_type! {
    #[il2cpp("UnityEngine", "SimulationOption")]
    enum SimulationOption: u16 {
        All = 3u16,
        IgnoreEmptyScenes = 2u16,
        None = 0u16,
        SyncTransforms = 1u16,
    }
}
