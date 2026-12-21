use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Audio+ProcessorFunction")]
cordl_type! {
    #[il2cpp("UnityEngine.Audio", "ProcessorFunction")]
    enum ProcessorFunction: u32 {
        OutputProcess = 4u32,
        OutputProcessEarly = 3u32,
        OutputProcessEnd = 5u32,
        OutputRemoved = 6u32,
        Process = 1u32,
        Update = 2u32,
    }
}
