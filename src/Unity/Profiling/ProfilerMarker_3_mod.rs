use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Profiling+ProfilerMarker_3")]
cordl_type! {
    #[il2cpp("Unity.Profiling", "ProfilerMarker`3", feature = "Unity+Profiling+ProfilerMarker_3")]
    struct ProfilerMarker_3<TP1, TP2, TP3>, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
        types {
            #[cfg(feature = "Unity+Profiling+ProfilerMarker_3+AutoScope")]
            pub AutoScope = crate::Unity::Profiling::ProfilerMarker_3_AutoScope<TP1, TP2, TP3>;
        }
        methods {
            inst fn Auto(p1: TP1, p2: TP2, p3: TP3) -> crate::Unity::Profiling::ProfilerMarker_3_AutoScope<TP1, TP2, TP3>;
            inst fn Begin(p1: TP1, p2: TP2, p3: TP3);
            inst fn End();
            inst fn _ctor_Il2CppString0(name: __il::Gc<__il::Il2CppString>, param1Name: __il::Gc<__il::Il2CppString>, param2Name: __il::Gc<__il::Il2CppString>, param3Name: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_ProfilerCategory_Il2CppString1(category: crate::Unity::Profiling::ProfilerCategory, name: __il::Gc<__il::Il2CppString>, param1Name: __il::Gc<__il::Il2CppString>, param2Name: __il::Gc<__il::Il2CppString>, param3Name: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Profiling+ProfilerMarker_3+AutoScope")]
cordl_type! {
    #[il2cpp("Unity.Profiling", "ProfilerMarker`3/AutoScope", feature = "Unity+Profiling+ProfilerMarker_3+AutoScope")]
    struct ProfilerMarker_3_AutoScope<TP1, TP2, TP3>, default = zeroed {
        implements {
            crate::System::IDisposable,
        }
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
        methods {
            inst fn Dispose();
            inst fn _ctor(marker: crate::Unity::Profiling::ProfilerMarker_3<TP1, TP2, TP3>, p1: TP1, p2: TP2, p3: TP3) = ".ctor";
        }
    }
}
