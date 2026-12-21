use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Profiling+LowLevel+Unsafe+ProfilerUnsafeUtility")]
cordl_type! {
    #[il2cpp("Unity.Profiling.LowLevel.Unsafe", "ProfilerUnsafeUtility", feature = "Unity+Profiling+LowLevel+Unsafe+ProfilerUnsafeUtility")]
    class ProfilerUnsafeUtility: __il::Il2CppObject {
        methods {
            static fn BeginSample(markerPtr: crate::System::IntPtr);
            static fn CreateCategory__Unmanaged(name: __il::Gc<__il::Il2CppObject>, nameLen: i32, colorIndex: crate::Unity::Profiling::ProfilerCategoryColor) -> u16;
            static fn CreateCounterValue__Unmanaged(counterPtr: __il::ByRefMut<crate::System::IntPtr>, name: __il::Gc<__il::Il2CppObject>, nameLen: i32, categoryId: u16, flags: crate::Unity::Profiling::LowLevel::MarkerFlags, dataType: u8, dataUnit: u8, dataSize: i32, counterOptions: crate::Unity::Profiling::ProfilerCounterOptions) -> __il::Gc<__il::Il2CppObject>;
            static fn CreateMarker(name: __il::Gc<__il::Il2CppString>, categoryId: u16, flags: crate::Unity::Profiling::LowLevel::MarkerFlags, metadataCount: i32) -> crate::System::IntPtr;
            static fn CreateMarker_Injected(name: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, categoryId: u16, flags: crate::Unity::Profiling::LowLevel::MarkerFlags, metadataCount: i32) -> crate::System::IntPtr;
            static fn CreateMarker__Unmanaged(name: __il::Gc<__il::Il2CppObject>, nameLen: i32, categoryId: u16, flags: crate::Unity::Profiling::LowLevel::MarkerFlags, metadataCount: i32) -> crate::System::IntPtr;
            static fn EndSample(markerPtr: crate::System::IntPtr);
            static fn GetCategoryDescription(categoryId: u16) -> crate::Unity::Profiling::LowLevel::Unsafe::ProfilerCategoryDescription;
            static fn GetCategoryDescription_Injected(categoryId: u16, ret: __il::ByRefMut<crate::Unity::Profiling::LowLevel::Unsafe::ProfilerCategoryDescription>);
            static fn GetOrCreateMemLabel(areaName: __il::Gc<__il::Il2CppString>, objectName: __il::Gc<__il::Il2CppString>) -> crate::System::IntPtr;
            static fn GetOrCreateMemLabel_Injected(areaName: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, objectName: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>) -> crate::System::IntPtr;
            static fn GetOrCreateMemLabel__Unmanaged(areaName: __il::Gc<__il::Il2CppObject>, areaNameLen: i32, objectName: __il::Gc<__il::Il2CppObject>, objectNameLen: i32) -> crate::System::IntPtr;
            static fn SetMarkerMetadata__Unmanaged(markerPtr: crate::System::IntPtr, index: i32, name: __il::Gc<__il::Il2CppObject>, nameLen: i32, _cordl_type: u8, unit: u8);
            static fn Utf8ToString(chars: __il::Gc<__il::Il2CppObject>, charsLen: i32) -> __il::Gc<__il::Il2CppString>;
        }
    }
}
