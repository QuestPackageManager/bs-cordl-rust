use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Audio+AudioContainerElement")]
cordl_type! {
    #[il2cpp("UnityEngine.Audio", "AudioContainerElement", feature = "UnityEngine+Audio+AudioContainerElement")]
    class AudioContainerElement: crate::UnityEngine::Object, marker = UnityObject {
        methods {
            static fn Internal_Create(_cordl_self: __il::Gc<crate::UnityEngine::Audio::AudioContainerElement>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_audioClip() -> __il::Gc<crate::UnityEngine::AudioClip>;
            static fn get_audioClip_Injected(_unity_self: crate::System::IntPtr) -> crate::System::IntPtr;
            inst fn get_enabled() -> bool;
            static fn get_enabled_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_volume() -> f32;
            static fn get_volume_Injected(_unity_self: crate::System::IntPtr) -> f32;
            inst fn set_audioClip(value: __il::Gc<crate::UnityEngine::AudioClip>);
            static fn set_audioClip_Injected(_unity_self: crate::System::IntPtr, value: crate::System::IntPtr);
            inst fn set_enabled(value: bool);
            static fn set_enabled_Injected(_unity_self: crate::System::IntPtr, value: bool);
            inst fn set_volume(value: f32);
            static fn set_volume_Injected(_unity_self: crate::System::IntPtr, value: f32);
        }
    }
}
