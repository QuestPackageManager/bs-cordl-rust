use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRHaptics")]
cordl_type! {
    #[il2cpp("", "OVRHaptics", feature = "OVRHaptics")]
    class OVRHaptics: __il::Il2CppObject {
        types {
            #[cfg(feature = "OVRHaptics+Config")]
            pub Config = crate::GlobalNamespace::OVRHaptics_Config;
            #[cfg(feature = "OVRHaptics+OVRHapticsChannel")]
            pub OVRHapticsChannel = crate::GlobalNamespace::OVRHaptics_OVRHapticsChannel;
            #[cfg(feature = "OVRHaptics+OVRHapticsOutput")]
            pub OVRHapticsOutput = crate::GlobalNamespace::OVRHaptics_OVRHapticsOutput;
        }
        methods {
            static fn Process();
        }
    }
}
#[cfg(feature = "cordl_class_OVRHaptics+Config")]
cordl_type! {
    #[il2cpp("", "OVRHaptics/Config", feature = "OVRHaptics+Config")]
    class OVRHaptics_Config: __il::Il2CppObject {
        methods {
            static fn Load();
            static fn get_MaximumBufferSamplesCount() -> i32;
            static fn get_MinimumBufferSamplesCount() -> i32;
            static fn get_MinimumSafeSamplesQueued() -> i32;
            static fn get_OptimalBufferSamplesCount() -> i32;
            static fn get_SampleRateHz() -> i32;
            static fn get_SampleSizeInBytes() -> i32;
            static fn set_MaximumBufferSamplesCount(value: i32);
            static fn set_MinimumBufferSamplesCount(value: i32);
            static fn set_MinimumSafeSamplesQueued(value: i32);
            static fn set_OptimalBufferSamplesCount(value: i32);
            static fn set_SampleRateHz(value: i32);
            static fn set_SampleSizeInBytes(value: i32);
        }
    }
}
#[cfg(feature = "cordl_class_OVRHaptics+OVRHapticsChannel")]
cordl_type! {
    #[il2cpp("", "OVRHaptics/OVRHapticsChannel", feature = "OVRHaptics+OVRHapticsChannel")]
    class OVRHaptics_OVRHapticsChannel: __il::Il2CppObject {
        fields {
            pub m_output: __il::Gc<crate::GlobalNamespace::OVRHaptics_OVRHapticsOutput>,
        }
        methods {
            inst fn Clear();
            inst fn Mix(clip: __il::Gc<crate::GlobalNamespace::OVRHapticsClip>);
            ctor fn New(outputIndex: u32);
            inst fn Preempt(clip: __il::Gc<crate::GlobalNamespace::OVRHapticsClip>);
            inst fn Queue(clip: __il::Gc<crate::GlobalNamespace::OVRHapticsClip>);
            inst fn _ctor(outputIndex: u32) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVRHaptics+OVRHapticsOutput")]
cordl_type! {
    #[il2cpp("", "OVRHaptics/OVRHapticsOutput", feature = "OVRHaptics+OVRHapticsOutput")]
    class OVRHaptics_OVRHapticsOutput: __il::Il2CppObject {
        fields {
            pub m_lowLatencyMode: bool,
            pub m_prevSamplesQueued: i32,
            pub m_prevSamplesQueuedTime: f32,
            pub m_numPredictionHits: i32,
            pub m_numPredictionMisses: i32,
            pub m_numUnderruns: i32,
            pub m_pendingClips: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::OVRHaptics_OVRHapticsOutput_ClipPlaybackTracker>>>,
            pub m_controller: u32,
            pub m_nativeBuffer: __il::Gc<crate::GlobalNamespace::OVRNativeBuffer>,
            pub PrevSampleRateHz: i32,
        }
        types {
            #[cfg(feature = "OVRHaptics+OVRHapticsOutput+ClipPlaybackTracker")]
            pub ClipPlaybackTracker = crate::GlobalNamespace::OVRHaptics_OVRHapticsOutput_ClipPlaybackTracker;
        }
        methods {
            inst fn Clear();
            inst fn Mix(clip: __il::Gc<crate::GlobalNamespace::OVRHapticsClip>);
            ctor fn New(controller: u32);
            inst fn Preempt(clip: __il::Gc<crate::GlobalNamespace::OVRHapticsClip>);
            inst fn Process();
            inst fn Queue(clip: __il::Gc<crate::GlobalNamespace::OVRHapticsClip>);
            inst fn _ctor(controller: u32) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVRHaptics+OVRHapticsOutput+ClipPlaybackTracker")]
cordl_type! {
    #[il2cpp("", "OVRHaptics/OVRHapticsOutput/ClipPlaybackTracker", feature = "OVRHaptics+OVRHapticsOutput+ClipPlaybackTracker")]
    class OVRHaptics_OVRHapticsOutput_ClipPlaybackTracker: __il::Il2CppObject {
        fields {
            pub _ReadCount_k__BackingField: i32,
            pub _Clip_k__BackingField: __il::Gc<crate::GlobalNamespace::OVRHapticsClip>,
        }
        methods {
            ctor fn New(clip: __il::Gc<crate::GlobalNamespace::OVRHapticsClip>);
            inst fn _ctor(clip: __il::Gc<crate::GlobalNamespace::OVRHapticsClip>) = ".ctor";
            inst fn get_Clip() -> __il::Gc<crate::GlobalNamespace::OVRHapticsClip>;
            inst fn get_ReadCount() -> i32;
            inst fn set_Clip(value: __il::Gc<crate::GlobalNamespace::OVRHapticsClip>);
            inst fn set_ReadCount(value: i32);
        }
    }
}
