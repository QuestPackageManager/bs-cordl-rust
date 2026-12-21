use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+ProfilingScope")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ProfilingScope", feature = "UnityEngine+Rendering+ProfilingScope")]
    struct ProfilingScope, default = zeroed {
        implements {
            crate::System::IDisposable,
        }
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
        methods {
            inst fn Dispose();
            inst fn _ctor_BaseCommandBuffer_ProfilingSampler2(cmd: __il::Gc<crate::UnityEngine::Rendering::BaseCommandBuffer>, sampler: __il::Gc<crate::UnityEngine::Rendering::ProfilingSampler>) = ".ctor";
            inst fn _ctor_CommandBuffer_ProfilingSampler1(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, sampler: __il::Gc<crate::UnityEngine::Rendering::ProfilingSampler>) = ".ctor";
            inst fn _ctor_ProfilingSampler0(sampler: __il::Gc<crate::UnityEngine::Rendering::ProfilingSampler>) = ".ctor";
        }
    }
}
