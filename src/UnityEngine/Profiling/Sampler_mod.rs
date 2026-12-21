use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Profiling+Sampler")]
cordl_type! {
    #[il2cpp("UnityEngine.Profiling", "Sampler", feature = "UnityEngine+Profiling+Sampler")]
    class Sampler: __il::Il2CppObject {
        fields {
            pub m_Ptr: crate::System::IntPtr,
        }
        methods {
            inst fn GetRecorder() -> __il::Gc<crate::UnityEngine::Profiling::Recorder>;
            ctor fn New_0();
            ctor fn New_IntPtr1(ptr: crate::System::IntPtr);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_IntPtr1(ptr: crate::System::IntPtr) = ".ctor";
            inst fn get_isValid() -> bool;
        }
    }
}
