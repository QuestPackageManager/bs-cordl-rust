use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+SubPassDescriptor")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "SubPassDescriptor", feature = "UnityEngine+Rendering+SubPassDescriptor")]
    struct SubPassDescriptor {
        fields {
            pub inputs: crate::UnityEngine::Rendering::AttachmentIndexArray,
            pub colorOutputs: crate::UnityEngine::Rendering::AttachmentIndexArray,
            pub flags: crate::UnityEngine::Rendering::SubPassFlags,
        }
    }
}
