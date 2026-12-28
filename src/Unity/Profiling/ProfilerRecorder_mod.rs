use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Profiling+ProfilerRecorder")]
cordl_type! {
    #[il2cpp("Unity.Profiling", "ProfilerRecorder", feature = "Unity+Profiling+ProfilerRecorder")]
    struct ProfilerRecorder {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub handle: u64,
        }
        consts {
            SharedRecorder: i32 = 128i32;
        }
        types {
            #[cfg(feature = "Unity+Profiling+ProfilerRecorder+ControlOptions")]
            pub ControlOptions = crate::Unity::Profiling::ProfilerRecorder_ControlOptions;
            #[cfg(feature = "Unity+Profiling+ProfilerRecorder+CountOptions")]
            pub CountOptions = crate::Unity::Profiling::ProfilerRecorder_CountOptions;
        }
        methods {
            inst fn CheckInitializedAndThrow();
            static fn Control(handle: crate::Unity::Profiling::ProfilerRecorder, options: crate::Unity::Profiling::ProfilerRecorder_ControlOptions);
            static fn Control_Injected(handle: __il::ByRef<crate::Unity::Profiling::ProfilerRecorder>, options: crate::Unity::Profiling::ProfilerRecorder_ControlOptions);
            static fn Create(statHandle: crate::Unity::Profiling::LowLevel::Unsafe::ProfilerRecorderHandle, maxSampleCount: i32, options: crate::Unity::Profiling::ProfilerRecorderOptions) -> crate::Unity::Profiling::ProfilerRecorder;
            static fn Create_Injected(statHandle: __il::ByRef<crate::Unity::Profiling::LowLevel::Unsafe::ProfilerRecorderHandle>, maxSampleCount: i32, options: crate::Unity::Profiling::ProfilerRecorderOptions, ret: __il::ByRefMut<crate::Unity::Profiling::ProfilerRecorder>);
            inst fn Dispose();
            static fn GetCount(handle: crate::Unity::Profiling::ProfilerRecorder, countOptions: crate::Unity::Profiling::ProfilerRecorder_CountOptions) -> i32;
            static fn GetCount_Injected(handle: __il::ByRef<crate::Unity::Profiling::ProfilerRecorder>, countOptions: crate::Unity::Profiling::ProfilerRecorder_CountOptions) -> i32;
            static fn GetLastValue(handle: crate::Unity::Profiling::ProfilerRecorder) -> i64;
            static fn GetLastValue_Injected(handle: __il::ByRef<crate::Unity::Profiling::ProfilerRecorder>) -> i64;
            static fn GetRunning(handle: crate::Unity::Profiling::ProfilerRecorder) -> bool;
            static fn GetRunning_Injected(handle: __il::ByRef<crate::Unity::Profiling::ProfilerRecorder>) -> bool;
            inst fn GetSample(index: i32) -> crate::Unity::Profiling::ProfilerRecorderSample;
            static fn GetSampleInternal(handle: crate::Unity::Profiling::ProfilerRecorder, index: i32) -> crate::Unity::Profiling::ProfilerRecorderSample;
            static fn GetSampleInternal_Injected(handle: __il::ByRef<crate::Unity::Profiling::ProfilerRecorder>, index: i32, ret: __il::ByRefMut<crate::Unity::Profiling::ProfilerRecorderSample>);
            static fn GetValid(handle: crate::Unity::Profiling::ProfilerRecorder) -> bool;
            static fn GetValid_Injected(handle: __il::ByRef<crate::Unity::Profiling::ProfilerRecorder>) -> bool;
            static fn GetValueUnitType(handle: crate::Unity::Profiling::ProfilerRecorder) -> crate::Unity::Profiling::ProfilerMarkerDataUnit;
            static fn GetValueUnitType_Injected(handle: __il::ByRef<crate::Unity::Profiling::ProfilerRecorder>) -> crate::Unity::Profiling::ProfilerMarkerDataUnit;
            static fn GetWrapped(handle: crate::Unity::Profiling::ProfilerRecorder) -> bool;
            static fn GetWrapped_Injected(handle: __il::ByRef<crate::Unity::Profiling::ProfilerRecorder>) -> bool;
            inst fn Start();
            static fn StartNew(category: crate::Unity::Profiling::ProfilerCategory, statName: __il::Gc<__il::Il2CppString>, capacity: i32, options: crate::Unity::Profiling::ProfilerRecorderOptions) -> crate::Unity::Profiling::ProfilerRecorder;
            inst fn Stop();
            inst fn _ctor_ProfilerCategory_Il2CppObject_i32_i32_ProfilerRecorderOptions0(category: crate::Unity::Profiling::ProfilerCategory, statName: __il::Gc<__il::Il2CppObject>, statNameLen: i32, capacity: i32, options: crate::Unity::Profiling::ProfilerRecorderOptions) = ".ctor";
            inst fn _ctor_ProfilerRecorderHandle_i32_ProfilerRecorderOptions1(statHandle: crate::Unity::Profiling::LowLevel::Unsafe::ProfilerRecorderHandle, capacity: i32, options: crate::Unity::Profiling::ProfilerRecorderOptions) = ".ctor";
            inst fn get_Capacity() -> i32;
            inst fn get_Count() -> i32;
            inst fn get_IsRunning() -> bool;
            inst fn get_LastValue() -> i64;
            inst fn get_UnitType() -> crate::Unity::Profiling::ProfilerMarkerDataUnit;
            inst fn get_Valid() -> bool;
            inst fn get_WrappedAround() -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Profiling+ProfilerRecorder+ControlOptions")]
cordl_type! {
    #[il2cpp("Unity.Profiling", "ProfilerRecorder/ControlOptions")]
    enum ProfilerRecorder_ControlOptions: i32 {
        Start = 0i32,
        Stop = 1i32,
        Reset = 2i32,
        Release = 4i32,
        SetFilterToCurrentThread = 5i32,
        SetToCollectFromAllThreads = 6i32,
    }
}
#[cfg(feature = "cordl_class_Unity+Profiling+ProfilerRecorder+CountOptions")]
cordl_type! {
    #[il2cpp("Unity.Profiling", "ProfilerRecorder/CountOptions")]
    enum ProfilerRecorder_CountOptions: i32 {
        Count = 0i32,
        MaxCount = 1i32,
    }
}
