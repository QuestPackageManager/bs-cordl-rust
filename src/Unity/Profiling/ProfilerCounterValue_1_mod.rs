use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Profiling+ProfilerCounterValue_1")]
cordl_type! {
    #[il2cpp("Unity.Profiling", "ProfilerCounterValue`1", feature = "Unity+Profiling+ProfilerCounterValue_1")]
    struct ProfilerCounterValue_1<T>, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
        methods {
            inst fn Sample();
            inst fn _ctor_Il2CppString0(name: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_Il2CppString_ProfilerMarkerDataUnit1(name: __il::Gc<__il::Il2CppString>, dataUnit: crate::Unity::Profiling::ProfilerMarkerDataUnit) = ".ctor";
            inst fn _ctor_Il2CppString_ProfilerMarkerDataUnit_ProfilerCounterOptions2(name: __il::Gc<__il::Il2CppString>, dataUnit: crate::Unity::Profiling::ProfilerMarkerDataUnit, counterOptions: crate::Unity::Profiling::ProfilerCounterOptions) = ".ctor";
            inst fn _ctor_ProfilerCategory_Il2CppString_ProfilerMarkerDataUnit3(category: crate::Unity::Profiling::ProfilerCategory, name: __il::Gc<__il::Il2CppString>, dataUnit: crate::Unity::Profiling::ProfilerMarkerDataUnit) = ".ctor";
            inst fn _ctor_ProfilerCategory_Il2CppString_ProfilerMarkerDataUnit_ProfilerCounterOptions4(category: crate::Unity::Profiling::ProfilerCategory, name: __il::Gc<__il::Il2CppString>, dataUnit: crate::Unity::Profiling::ProfilerMarkerDataUnit, counterOptions: crate::Unity::Profiling::ProfilerCounterOptions) = ".ctor";
            inst fn get_Value() -> T;
            inst fn set_Value(value: T);
        }
    }
}
