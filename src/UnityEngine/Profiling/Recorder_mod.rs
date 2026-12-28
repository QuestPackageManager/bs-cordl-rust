use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Profiling+Recorder")]
cordl_type! {
    #[il2cpp("UnityEngine.Profiling", "Recorder", feature = "UnityEngine+Profiling+Recorder")]
    class Recorder: __il::Il2CppObject {
        fields {
            pub m_RecorderCPU: crate::Unity::Profiling::ProfilerRecorder,
            pub m_RecorderGPU: crate::Unity::Profiling::ProfilerRecorder,
        }
        consts {
            s_RecorderDefaultOptions: i32 = 153i32;
        }
        methods {
            virtual(1) fn Finalize();
            ctor fn New_0();
            ctor fn New_ProfilerRecorderHandle1(handle: crate::Unity::Profiling::LowLevel::Unsafe::ProfilerRecorderHandle);
            inst fn SetEnabled(state: bool);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_ProfilerRecorderHandle1(handle: crate::Unity::Profiling::LowLevel::Unsafe::ProfilerRecorderHandle) = ".ctor";
            inst fn get_elapsedNanoseconds() -> i64;
            inst fn get_enabled() -> bool;
            inst fn get_gpuElapsedNanoseconds() -> i64;
            inst fn get_gpuSampleBlockCount() -> i32;
            inst fn get_sampleBlockCount() -> i32;
            inst fn set_enabled(value: bool);
        }
    }
}
