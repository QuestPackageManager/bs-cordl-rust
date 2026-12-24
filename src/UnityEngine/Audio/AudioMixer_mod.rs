use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Audio+AudioMixer")]
cordl_type! {
    #[il2cpp("UnityEngine.Audio", "AudioMixer", feature = "UnityEngine+Audio+AudioMixer")]
    class AudioMixer: crate::UnityEngine::Object, marker = UnityObject {
        methods {
            inst fn ClearFloat(name: __il::Gc<__il::Il2CppString>) -> bool;
            static fn ClearFloat_Injected(_unity_self: crate::System::IntPtr, name: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>) -> bool;
            inst fn FindMatchingGroups(subPath: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Audio::AudioMixerGroup>>>;
            static fn FindMatchingGroups_Injected(_unity_self: crate::System::IntPtr, subPath: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Audio::AudioMixerGroup>>>;
            inst fn FindSnapshot(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::UnityEngine::Audio::AudioMixerSnapshot>;
            static fn FindSnapshot_Injected(_unity_self: crate::System::IntPtr, name: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>) -> crate::System::IntPtr;
            inst fn GetAbsoluteAudibilityFromGroup(group: __il::Gc<crate::UnityEngine::Audio::AudioMixerGroup>) -> f32;
            static fn GetAbsoluteAudibilityFromGroup_Injected(_unity_self: crate::System::IntPtr, group: crate::System::IntPtr) -> f32;
            inst fn GetFloat(name: __il::Gc<__il::Il2CppString>, value: __il::ByRefMut<f32>) -> bool;
            static fn GetFloat_Injected(_unity_self: crate::System::IntPtr, name: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, value: __il::ByRefMut<f32>) -> bool;
            ctor fn New();
            inst fn SetFloat(name: __il::Gc<__il::Il2CppString>, value: f32) -> bool;
            static fn SetFloat_Injected(_unity_self: crate::System::IntPtr, name: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, value: f32) -> bool;
            inst fn TransitionToSnapshot(snapshot: __il::Gc<crate::UnityEngine::Audio::AudioMixerSnapshot>, timeToReach: f32);
            inst fn TransitionToSnapshotInternal(snapshot: __il::Gc<crate::UnityEngine::Audio::AudioMixerSnapshot>, timeToReach: f32);
            static fn TransitionToSnapshotInternal_Injected(_unity_self: crate::System::IntPtr, snapshot: crate::System::IntPtr, timeToReach: f32);
            inst fn TransitionToSnapshots(snapshots: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Audio::AudioMixerSnapshot>>>, weights: __il::Gc<__il::Il2CppArray<f32>>, timeToReach: f32);
            static fn TransitionToSnapshots_Injected(_unity_self: crate::System::IntPtr, snapshots: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Audio::AudioMixerSnapshot>>>, weights: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, timeToReach: f32);
            inst fn _ctor() = ".ctor";
            inst fn get_outputAudioMixerGroup() -> __il::Gc<crate::UnityEngine::Audio::AudioMixerGroup>;
            static fn get_outputAudioMixerGroup_Injected(_unity_self: crate::System::IntPtr) -> crate::System::IntPtr;
            inst fn get_updateMode() -> crate::UnityEngine::Audio::AudioMixerUpdateMode;
            static fn get_updateMode_Injected(_unity_self: crate::System::IntPtr) -> crate::UnityEngine::Audio::AudioMixerUpdateMode;
            inst fn set_outputAudioMixerGroup(value: __il::Gc<crate::UnityEngine::Audio::AudioMixerGroup>);
            static fn set_outputAudioMixerGroup_Injected(_unity_self: crate::System::IntPtr, value: crate::System::IntPtr);
            inst fn set_updateMode(value: crate::UnityEngine::Audio::AudioMixerUpdateMode);
            static fn set_updateMode_Injected(_unity_self: crate::System::IntPtr, value: crate::UnityEngine::Audio::AudioMixerUpdateMode);
        }
    }
}
