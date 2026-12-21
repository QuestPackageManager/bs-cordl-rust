use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Profiling+LowLevel+Unsafe+ProfilerRecorderDescription")]
cordl_type! {
    #[il2cpp("Unity.Profiling.LowLevel.Unsafe", "ProfilerRecorderDescription", feature = "Unity+Profiling+LowLevel+Unsafe+ProfilerRecorderDescription")]
    struct ProfilerRecorderDescription, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<24, u64>,
        }
        methods {
            inst fn get_Category() -> crate::Unity::Profiling::ProfilerCategory;
            inst fn get_Flags() -> crate::Unity::Profiling::LowLevel::MarkerFlags;
            inst fn get_Name() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
