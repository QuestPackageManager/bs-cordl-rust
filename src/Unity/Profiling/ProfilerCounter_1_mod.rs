use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Profiling+ProfilerCounter_1")]
cordl_type! {
    #[il2cpp("Unity.Profiling", "ProfilerCounter`1", feature = "Unity+Profiling+ProfilerCounter_1")]
    struct ProfilerCounter_1<T>, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
        methods {
            inst fn Sample(value: T);
            inst fn _ctor(category: crate::Unity::Profiling::ProfilerCategory, name: __il::Gc<__il::Il2CppString>, dataUnit: crate::Unity::Profiling::ProfilerMarkerDataUnit) = ".ctor";
        }
    }
}
