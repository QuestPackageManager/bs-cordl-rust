use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Profiling+CustomSampler")]
cordl_type! {
    #[il2cpp("UnityEngine.Profiling", "CustomSampler", feature = "UnityEngine+Profiling+CustomSampler")]
    class CustomSampler: crate::UnityEngine::Profiling::Sampler {
        types {
            #[cfg(feature = "UnityEngine+Profiling+CustomSampler+BindingsMarshaller")]
            pub BindingsMarshaller = crate::UnityEngine::Profiling::CustomSampler_BindingsMarshaller;
        }
        methods {
            static fn Create(name: __il::Gc<__il::Il2CppString>, collectGpuData: bool) -> __il::Gc<crate::UnityEngine::Profiling::CustomSampler>;
            ctor fn New_0();
            ctor fn New_IntPtr1(ptr: crate::System::IntPtr);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_IntPtr1(ptr: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Profiling+CustomSampler+BindingsMarshaller")]
cordl_type! {
    #[il2cpp("UnityEngine.Profiling", "CustomSampler/BindingsMarshaller", feature = "UnityEngine+Profiling+CustomSampler+BindingsMarshaller")]
    class CustomSampler_BindingsMarshaller: __il::Il2CppObject {
        methods {
            static fn ConvertToNative(customSampler: __il::Gc<crate::UnityEngine::Profiling::CustomSampler>) -> crate::System::IntPtr;
        }
    }
}
