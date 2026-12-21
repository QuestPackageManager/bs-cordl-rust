use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+CPUSharedInstanceFlags")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "CPUSharedInstanceFlags", feature = "UnityEngine+Rendering+CPUSharedInstanceFlags")]
    struct CPUSharedInstanceFlags {
        fields {
            pub transformUpdateFlags: crate::UnityEngine::Rendering::TransformUpdateFlags,
            pub instanceFlags: crate::UnityEngine::Rendering::InstanceFlags,
        }
    }
}
