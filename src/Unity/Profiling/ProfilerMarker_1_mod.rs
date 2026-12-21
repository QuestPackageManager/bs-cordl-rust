use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Profiling+ProfilerMarker_1")]
cordl_type! {
    #[il2cpp("Unity.Profiling", "ProfilerMarker`1", feature = "Unity+Profiling+ProfilerMarker_1")]
    struct ProfilerMarker_1<TP1>, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
        types {
            #[cfg(feature = "Unity+Profiling+ProfilerMarker_1+AutoScope")]
            pub AutoScope = crate::Unity::Profiling::ProfilerMarker_1_AutoScope<TP1>;
        }
        methods {
            inst fn Auto(p1: TP1) -> crate::Unity::Profiling::ProfilerMarker_1_AutoScope<TP1>;
            inst fn Begin(p1: TP1);
            inst fn End();
            inst fn _ctor_Il2CppString0(name: __il::Gc<__il::Il2CppString>, param1Name: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_ProfilerCategory_Il2CppString1(category: crate::Unity::Profiling::ProfilerCategory, name: __il::Gc<__il::Il2CppString>, param1Name: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Profiling+ProfilerMarker_1+AutoScope")]
cordl_type! {
    #[il2cpp("Unity.Profiling", "ProfilerMarker`1/AutoScope", feature = "Unity+Profiling+ProfilerMarker_1+AutoScope")]
    struct ProfilerMarker_1_AutoScope<TP1>, default = zeroed {
        implements {
            crate::System::IDisposable,
        }
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
        methods {
            inst fn Dispose();
            inst fn _ctor(marker: crate::Unity::Profiling::ProfilerMarker_1<TP1>, p1: TP1) = ".ctor";
        }
    }
}
