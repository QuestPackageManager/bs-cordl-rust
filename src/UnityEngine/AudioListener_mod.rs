use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+AudioListener")]
cordl_type! {
    #[il2cpp("UnityEngine", "AudioListener", feature = "UnityEngine+AudioListener")]
    class AudioListener: crate::UnityEngine::AudioBehaviour, marker = UnityObject {
        methods {
            static fn GetOutputDataHelper(samples: __il::Gc<__il::Il2CppArray<f32>>, channel: i32);
            static fn GetOutputDataHelper_Injected(samples: __il::ByRefMut<crate::UnityEngine::Bindings::BlittableArrayWrapper>, channel: i32);
            static fn GetOutputData_Il2CppArray1(samples: __il::Gc<__il::Il2CppArray<f32>>, channel: i32) = "GetOutputData";
            static fn GetOutputData_i32_0(numSamples: i32, channel: i32) -> __il::Gc<__il::Il2CppArray<f32>> = "GetOutputData";
            static fn GetSpectrumDataHelper(samples: __il::Gc<__il::Il2CppArray<f32>>, channel: i32, window: crate::UnityEngine::FFTWindow);
            static fn GetSpectrumDataHelper_Injected(samples: __il::ByRefMut<crate::UnityEngine::Bindings::BlittableArrayWrapper>, channel: i32, window: crate::UnityEngine::FFTWindow);
            static fn GetSpectrumData_Il2CppArray1(samples: __il::Gc<__il::Il2CppArray<f32>>, channel: i32, window: crate::UnityEngine::FFTWindow) = "GetSpectrumData";
            static fn GetSpectrumData_i32_0(numSamples: i32, channel: i32, window: crate::UnityEngine::FFTWindow) -> __il::Gc<__il::Il2CppArray<f32>> = "GetSpectrumData";
            ctor fn New();
            inst fn _ctor() = ".ctor";
            static fn get_pause() -> bool;
            inst fn get_velocityUpdateMode() -> crate::UnityEngine::AudioVelocityUpdateMode;
            static fn get_velocityUpdateMode_Injected(_unity_self: crate::System::IntPtr) -> crate::UnityEngine::AudioVelocityUpdateMode;
            static fn get_volume() -> f32;
            static fn set_pause(value: bool);
            inst fn set_velocityUpdateMode(value: crate::UnityEngine::AudioVelocityUpdateMode);
            static fn set_velocityUpdateMode_Injected(_unity_self: crate::System::IntPtr, value: crate::UnityEngine::AudioVelocityUpdateMode);
            static fn set_volume(value: f32);
        }
    }
}
