use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Profiling+LowLevel+Unsafe+ProfilerRecorderHandle")]
cordl_type! {
    #[il2cpp("Unity.Profiling.LowLevel.Unsafe", "ProfilerRecorderHandle", feature = "Unity+Profiling+LowLevel+Unsafe+ProfilerRecorderHandle")]
    struct ProfilerRecorderHandle, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<8, u64>,
        }
        accessors {
            safe fn handle, set_handle: u64 = 0x0;
        }
        methods {
            static fn GetAvailable(outRecorderHandleList: __il::Gc<crate::System::Collections::Generic::List_1<crate::Unity::Profiling::LowLevel::Unsafe::ProfilerRecorderHandle>>);
            static fn GetAvailable_Injected(outRecorderHandleList: __il::ByRefMut<crate::UnityEngine::Bindings::BlittableListWrapper>);
            static fn GetByName(category: crate::Unity::Profiling::ProfilerCategory, name: __il::Gc<__il::Il2CppObject>, nameLen: i32) -> crate::Unity::Profiling::LowLevel::Unsafe::ProfilerRecorderHandle;
            static fn GetByName_Unsafe(category: crate::Unity::Profiling::ProfilerCategory, name: __il::Gc<__il::Il2CppObject>, nameLen: i32) -> crate::Unity::Profiling::LowLevel::Unsafe::ProfilerRecorderHandle;
            static fn GetByName_Unsafe_Injected(category: __il::ByRef<crate::Unity::Profiling::ProfilerCategory>, name: __il::Gc<__il::Il2CppObject>, nameLen: i32, ret: __il::ByRefMut<crate::Unity::Profiling::LowLevel::Unsafe::ProfilerRecorderHandle>);
            static fn GetByName__Unmanaged(category: crate::Unity::Profiling::ProfilerCategory, name: __il::Gc<__il::Il2CppObject>, nameLen: i32) -> crate::Unity::Profiling::LowLevel::Unsafe::ProfilerRecorderHandle;
            static fn GetByName__Unmanaged_Injected(category: __il::ByRef<crate::Unity::Profiling::ProfilerCategory>, name: __il::Gc<__il::Il2CppObject>, nameLen: i32, ret: __il::ByRefMut<crate::Unity::Profiling::LowLevel::Unsafe::ProfilerRecorderHandle>);
            static fn GetDescription(handle: crate::Unity::Profiling::LowLevel::Unsafe::ProfilerRecorderHandle) -> crate::Unity::Profiling::LowLevel::Unsafe::ProfilerRecorderDescription;
            static fn GetDescriptionInternal(handle: crate::Unity::Profiling::LowLevel::Unsafe::ProfilerRecorderHandle) -> crate::Unity::Profiling::LowLevel::Unsafe::ProfilerRecorderDescription;
            static fn GetDescriptionInternal_Injected(handle: __il::ByRef<crate::Unity::Profiling::LowLevel::Unsafe::ProfilerRecorderHandle>, ret: __il::ByRefMut<crate::Unity::Profiling::LowLevel::Unsafe::ProfilerRecorderDescription>);
            inst fn _ctor(handle: u64) = ".ctor";
            inst fn get_Valid() -> bool;
        }
    }
}
