use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+SimulationMode")]
cordl_type! {
    #[il2cpp("UnityEngine", "SimulationMode")]
    enum SimulationMode: i32 {
        FixedUpdate = 0i32,
        Script = 2i32,
        Update = 1i32,
    }
}
