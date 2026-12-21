use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+ProfilingSample")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ProfilingSample", feature = "UnityEngine+Rendering+ProfilingSample")]
    struct ProfilingSample {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_Cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>,
            pub m_Name: __il::Gc<__il::Il2CppString>,
            pub m_Disposed: bool,
            pub m_Sampler: __il::Gc<crate::UnityEngine::Profiling::CustomSampler>,
        }
        methods {
            inst fn Dispose_0() = "Dispose";
            inst fn Dispose__cordl_bool1(disposing: bool) = "Dispose";
            inst fn _ctor_CustomSampler0(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, name: __il::Gc<__il::Il2CppString>, sampler: __il::Gc<crate::UnityEngine::Profiling::CustomSampler>) = ".ctor";
            inst fn _ctor_Il2CppArray2(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, format: __il::Gc<__il::Il2CppString>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) = ".ctor";
            inst fn _ctor_Il2CppObject1(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, format: __il::Gc<__il::Il2CppString>, arg: __il::Gc<__il::Il2CppObject>) = ".ctor";
        }
    }
}
