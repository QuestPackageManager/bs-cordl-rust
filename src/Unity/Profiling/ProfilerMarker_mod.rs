use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Profiling+ProfilerMarker")]
cordl_type! {
    #[il2cpp("Unity.Profiling", "ProfilerMarker", feature = "Unity+Profiling+ProfilerMarker")]
    struct ProfilerMarker {
        fields {
            pub m_Ptr: crate::System::IntPtr,
        }
        types {
            #[cfg(feature = "Unity+Profiling+ProfilerMarker+AutoScope")]
            pub AutoScope = crate::Unity::Profiling::ProfilerMarker_AutoScope;
        }
        methods {
            inst fn Auto() -> crate::Unity::Profiling::ProfilerMarker_AutoScope;
            inst fn _ctor_Il2CppString0(name: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_ProfilerCategory_Il2CppString1(category: crate::Unity::Profiling::ProfilerCategory, name: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_Handle() -> crate::System::IntPtr;
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Profiling+ProfilerMarker+AutoScope")]
cordl_type! {
    #[il2cpp("Unity.Profiling", "ProfilerMarker/AutoScope", feature = "Unity+Profiling+ProfilerMarker+AutoScope")]
    struct ProfilerMarker_AutoScope {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_Ptr: crate::System::IntPtr,
        }
        methods {
            inst fn Dispose();
            inst fn _ctor(markerPtr: crate::System::IntPtr) = ".ctor";
        }
    }
}
