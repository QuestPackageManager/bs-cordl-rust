use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Profiling+ProfilerMarker_2")]
cordl_type! {
    #[il2cpp("Unity.Profiling", "ProfilerMarker`2", feature = "Unity+Profiling+ProfilerMarker_2")]
    struct ProfilerMarker_2<TP1, TP2>, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
        types {
            #[cfg(feature = "Unity+Profiling+ProfilerMarker_2+AutoScope")]
            pub AutoScope = crate::Unity::Profiling::ProfilerMarker_2_AutoScope<TP1, TP2>;
        }
        methods {
            inst fn Auto(p1: TP1, p2: TP2) -> crate::Unity::Profiling::ProfilerMarker_2_AutoScope<TP1, TP2>;
            inst fn Begin(p1: TP1, p2: TP2);
            inst fn End();
            inst fn _ctor_Il2CppString0(name: __il::Gc<__il::Il2CppString>, param1Name: __il::Gc<__il::Il2CppString>, param2Name: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_ProfilerCategory_Il2CppString1(category: crate::Unity::Profiling::ProfilerCategory, name: __il::Gc<__il::Il2CppString>, param1Name: __il::Gc<__il::Il2CppString>, param2Name: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Profiling+ProfilerMarker_2+AutoScope")]
cordl_type! {
    #[il2cpp("Unity.Profiling", "ProfilerMarker`2/AutoScope", feature = "Unity+Profiling+ProfilerMarker_2+AutoScope")]
    struct ProfilerMarker_2_AutoScope<TP1, TP2>, default = zeroed {
        implements {
            crate::System::IDisposable,
        }
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
        methods {
            inst fn Dispose();
            inst fn _ctor(marker: crate::Unity::Profiling::ProfilerMarker_2<TP1, TP2>, p1: TP1, p2: TP2) = ".ctor";
        }
    }
}
