use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+ProfilingSampler")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ProfilingSampler", feature = "UnityEngine+Rendering+ProfilingSampler")]
    class ProfilingSampler: __il::Il2CppObject {
        fields {
            pub _sampler_k__BackingField: __il::Gc<crate::UnityEngine::Profiling::CustomSampler>,
            pub _inlineSampler_k__BackingField: __il::Gc<crate::UnityEngine::Profiling::CustomSampler>,
            pub _name_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub m_Recorder: __il::Gc<crate::UnityEngine::Profiling::Recorder>,
            pub m_InlineRecorder: __il::Gc<crate::UnityEngine::Profiling::Recorder>,
        }
        methods {
            inst fn Begin(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>);
            inst fn End(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>);
            static fn Get<TEnum>(marker: TEnum) -> __il::Gc<crate::UnityEngine::Rendering::ProfilingSampler>;
            inst fn IsValid() -> bool;
            ctor fn New_1();
            ctor fn New_Il2CppString0(name: __il::Gc<__il::Il2CppString>);
            inst fn _ctor_1() = ".ctor";
            inst fn _ctor_Il2CppString0(name: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_cpuElapsedTime() -> f32;
            inst fn get_cpuSampleCount() -> i32;
            inst fn get_gpuElapsedTime() -> f32;
            inst fn get_gpuSampleCount() -> i32;
            inst fn get_inlineCpuElapsedTime() -> f32;
            inst fn get_inlineCpuSampleCount() -> i32;
            inst fn get_inlineSampler() -> __il::Gc<crate::UnityEngine::Profiling::CustomSampler>;
            inst fn get_name() -> __il::Gc<__il::Il2CppString>;
            inst fn get_sampler() -> __il::Gc<crate::UnityEngine::Profiling::CustomSampler>;
            inst fn set_enableRecording(value: bool);
            inst fn set_inlineSampler(value: __il::Gc<crate::UnityEngine::Profiling::CustomSampler>);
            inst fn set_name(value: __il::Gc<__il::Il2CppString>);
            inst fn set_sampler(value: __il::Gc<crate::UnityEngine::Profiling::CustomSampler>);
        }
    }
}
