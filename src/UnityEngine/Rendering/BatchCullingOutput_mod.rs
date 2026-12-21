use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+BatchCullingOutput")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "BatchCullingOutput", feature = "UnityEngine+Rendering+BatchCullingOutput")]
    struct BatchCullingOutput {
        fields {
            pub drawCommands: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::BatchCullingOutputDrawCommands>,
            pub customCullingResult: crate::Unity::Collections::NativeArray_1<crate::System::IntPtr>,
        }
    }
}
