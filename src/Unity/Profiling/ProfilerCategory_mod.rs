use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Profiling+ProfilerCategory")]
cordl_type! {
    #[il2cpp("Unity.Profiling", "ProfilerCategory", feature = "Unity+Profiling+ProfilerCategory")]
    struct ProfilerCategory, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<2, u16>,
        }
        accessors {
            safe fn m_CategoryId, set_m_CategoryId: u16 = 0x0;
        }
        methods {
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(category: u16) = ".ctor";
            static fn get_Internal() -> crate::Unity::Profiling::ProfilerCategory;
            static fn get_Memory() -> crate::Unity::Profiling::ProfilerCategory;
            inst fn get_Name() -> __il::Gc<__il::Il2CppString>;
            static fn get_Render() -> crate::Unity::Profiling::ProfilerCategory;
            static fn get_Scripts() -> crate::Unity::Profiling::ProfilerCategory;
            static fn op_Implicit(category: crate::Unity::Profiling::ProfilerCategory) -> u16;
        }
    }
}
