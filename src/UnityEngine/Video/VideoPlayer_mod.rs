use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Video+VideoPlayer")]
cordl_type! {
    #[il2cpp("UnityEngine.Video", "VideoPlayer", feature = "UnityEngine+Video+VideoPlayer")]
    class VideoPlayer: crate::UnityEngine::Behaviour, marker = UnityObject {
        fields {
            pub prepareCompleted: __il::Gc<crate::UnityEngine::Video::VideoPlayer_EventHandler>,
            pub loopPointReached: __il::Gc<crate::UnityEngine::Video::VideoPlayer_EventHandler>,
            pub started: __il::Gc<crate::UnityEngine::Video::VideoPlayer_EventHandler>,
            pub frameDropped: __il::Gc<crate::UnityEngine::Video::VideoPlayer_EventHandler>,
            pub errorReceived: __il::Gc<crate::UnityEngine::Video::VideoPlayer_ErrorEventHandler>,
            pub seekCompleted: __il::Gc<crate::UnityEngine::Video::VideoPlayer_EventHandler>,
            pub clockResyncOccurred: __il::Gc<crate::UnityEngine::Video::VideoPlayer_TimeEventHandler>,
            pub frameReady: __il::Gc<crate::UnityEngine::Video::VideoPlayer_FrameReadyEventHandler>,
        }
        types {
            #[cfg(feature = "UnityEngine+Video+VideoPlayer+ErrorEventHandler")]
            pub ErrorEventHandler = crate::UnityEngine::Video::VideoPlayer_ErrorEventHandler;
            #[cfg(feature = "UnityEngine+Video+VideoPlayer+EventHandler")]
            pub EventHandler = crate::UnityEngine::Video::VideoPlayer_EventHandler;
            #[cfg(feature = "UnityEngine+Video+VideoPlayer+FrameReadyEventHandler")]
            pub FrameReadyEventHandler = crate::UnityEngine::Video::VideoPlayer_FrameReadyEventHandler;
            #[cfg(feature = "UnityEngine+Video+VideoPlayer+TimeEventHandler")]
            pub TimeEventHandler = crate::UnityEngine::Video::VideoPlayer_TimeEventHandler;
        }
        methods {
            inst fn EnableAudioTrack(trackIndex: u16, enabled: bool);
            static fn EnableAudioTrack_Injected(_unity_self: crate::System::IntPtr, trackIndex: u16, enabled: bool);
            inst fn GetAudioChannelCount(trackIndex: u16) -> u16;
            static fn GetAudioChannelCount_Injected(_unity_self: crate::System::IntPtr, trackIndex: u16) -> u16;
            inst fn GetAudioLanguageCode(trackIndex: u16) -> __il::Gc<__il::Il2CppString>;
            static fn GetAudioLanguageCode_Injected(_unity_self: crate::System::IntPtr, trackIndex: u16, ret: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>);
            inst fn GetAudioSampleRate(trackIndex: u16) -> u32;
            static fn GetAudioSampleRate_Injected(_unity_self: crate::System::IntPtr, trackIndex: u16) -> u32;
            inst fn GetControlledAudioTrackCount() -> u16;
            static fn GetControlledAudioTrackCount_Injected(_unity_self: crate::System::IntPtr) -> u16;
            inst fn GetDirectAudioMute(trackIndex: u16) -> bool;
            static fn GetDirectAudioMute_Injected(_unity_self: crate::System::IntPtr, trackIndex: u16) -> bool;
            inst fn GetDirectAudioVolume(trackIndex: u16) -> f32;
            static fn GetDirectAudioVolume_Injected(_unity_self: crate::System::IntPtr, trackIndex: u16) -> f32;
            inst fn GetTargetAudioSource(trackIndex: u16) -> __il::Gc<crate::UnityEngine::AudioSource>;
            static fn GetTargetAudioSource_Injected(_unity_self: crate::System::IntPtr, trackIndex: u16) -> crate::System::IntPtr;
            static fn InvokeClockResyncOccurredCallback_Internal(source: __il::Gc<crate::UnityEngine::Video::VideoPlayer>, seconds: f64);
            static fn InvokeErrorReceivedCallback_Internal(source: __il::Gc<crate::UnityEngine::Video::VideoPlayer>, errorStr: __il::Gc<__il::Il2CppString>);
            static fn InvokeFrameDroppedCallback_Internal(source: __il::Gc<crate::UnityEngine::Video::VideoPlayer>);
            static fn InvokeFrameReadyCallback_Internal(source: __il::Gc<crate::UnityEngine::Video::VideoPlayer>, frameIdx: i64);
            static fn InvokeLoopPointReachedCallback_Internal(source: __il::Gc<crate::UnityEngine::Video::VideoPlayer>);
            static fn InvokePrepareCompletedCallback_Internal(source: __il::Gc<crate::UnityEngine::Video::VideoPlayer>);
            static fn InvokeSeekCompletedCallback_Internal(source: __il::Gc<crate::UnityEngine::Video::VideoPlayer>);
            static fn InvokeStartedCallback_Internal(source: __il::Gc<crate::UnityEngine::Video::VideoPlayer>);
            inst fn IsAudioTrackEnabled(trackIndex: u16) -> bool;
            static fn IsAudioTrackEnabled_Injected(_unity_self: crate::System::IntPtr, trackIndex: u16) -> bool;
            ctor fn New();
            inst fn Pause();
            static fn Pause_Injected(_unity_self: crate::System::IntPtr);
            inst fn Play();
            static fn Play_Injected(_unity_self: crate::System::IntPtr);
            inst fn Prepare();
            static fn Prepare_Injected(_unity_self: crate::System::IntPtr);
            inst fn SetControlledAudioTrackCount(value: u16);
            static fn SetControlledAudioTrackCount_Injected(_unity_self: crate::System::IntPtr, value: u16);
            inst fn SetDirectAudioMute(trackIndex: u16, mute: bool);
            static fn SetDirectAudioMute_Injected(_unity_self: crate::System::IntPtr, trackIndex: u16, mute: bool);
            inst fn SetDirectAudioVolume(trackIndex: u16, volume: f32);
            static fn SetDirectAudioVolume_Injected(_unity_self: crate::System::IntPtr, trackIndex: u16, volume: f32);
            inst fn SetTargetAudioSource(trackIndex: u16, source: __il::Gc<crate::UnityEngine::AudioSource>);
            static fn SetTargetAudioSource_Injected(_unity_self: crate::System::IntPtr, trackIndex: u16, source: crate::System::IntPtr);
            inst fn StepForward();
            static fn StepForward_Injected(_unity_self: crate::System::IntPtr);
            inst fn Stop();
            static fn Stop_Injected(_unity_self: crate::System::IntPtr);
            inst fn _ctor() = ".ctor";
            inst fn add_clockResyncOccurred(value: __il::Gc<crate::UnityEngine::Video::VideoPlayer_TimeEventHandler>);
            inst fn add_errorReceived(value: __il::Gc<crate::UnityEngine::Video::VideoPlayer_ErrorEventHandler>);
            inst fn add_frameDropped(value: __il::Gc<crate::UnityEngine::Video::VideoPlayer_EventHandler>);
            inst fn add_frameReady(value: __il::Gc<crate::UnityEngine::Video::VideoPlayer_FrameReadyEventHandler>);
            inst fn add_loopPointReached(value: __il::Gc<crate::UnityEngine::Video::VideoPlayer_EventHandler>);
            inst fn add_prepareCompleted(value: __il::Gc<crate::UnityEngine::Video::VideoPlayer_EventHandler>);
            inst fn add_seekCompleted(value: __il::Gc<crate::UnityEngine::Video::VideoPlayer_EventHandler>);
            inst fn add_started(value: __il::Gc<crate::UnityEngine::Video::VideoPlayer_EventHandler>);
            inst fn get_aspectRatio() -> crate::UnityEngine::Video::VideoAspectRatio;
            static fn get_aspectRatio_Injected(_unity_self: crate::System::IntPtr) -> crate::UnityEngine::Video::VideoAspectRatio;
            inst fn get_audioOutputMode() -> crate::UnityEngine::Video::VideoAudioOutputMode;
            static fn get_audioOutputMode_Injected(_unity_self: crate::System::IntPtr) -> crate::UnityEngine::Video::VideoAudioOutputMode;
            inst fn get_audioTrackCount() -> u16;
            static fn get_audioTrackCount_Injected(_unity_self: crate::System::IntPtr) -> u16;
            inst fn get_canSetDirectAudioVolume() -> bool;
            static fn get_canSetDirectAudioVolume_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_canSetPlaybackSpeed() -> bool;
            static fn get_canSetPlaybackSpeed_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_canSetSkipOnDrop() -> bool;
            static fn get_canSetSkipOnDrop_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_canSetTime() -> bool;
            inst fn get_canSetTimeSource() -> bool;
            static fn get_canSetTimeSource_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_canSetTimeUpdateMode() -> bool;
            static fn get_canSetTimeUpdateMode_Injected(_unity_self: crate::System::IntPtr) -> bool;
            static fn get_canSetTime_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_canStep() -> bool;
            static fn get_canStep_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_clip() -> __il::Gc<crate::UnityEngine::Video::VideoClip>;
            static fn get_clip_Injected(_unity_self: crate::System::IntPtr) -> crate::System::IntPtr;
            inst fn get_clockTime() -> f64;
            static fn get_clockTime_Injected(_unity_self: crate::System::IntPtr) -> f64;
            inst fn get_controlledAudioTrackCount() -> u16;
            static fn get_controlledAudioTrackMaxCount() -> u16;
            inst fn get_externalReferenceTime() -> f64;
            static fn get_externalReferenceTime_Injected(_unity_self: crate::System::IntPtr) -> f64;
            inst fn get_frame() -> i64;
            inst fn get_frameCount() -> u64;
            static fn get_frameCount_Injected(_unity_self: crate::System::IntPtr) -> u64;
            inst fn get_frameRate() -> f32;
            static fn get_frameRate_Injected(_unity_self: crate::System::IntPtr) -> f32;
            static fn get_frame_Injected(_unity_self: crate::System::IntPtr) -> i64;
            inst fn get_height() -> u32;
            static fn get_height_Injected(_unity_self: crate::System::IntPtr) -> u32;
            inst fn get_isLooping() -> bool;
            static fn get_isLooping_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_isPaused() -> bool;
            static fn get_isPaused_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_isPlaying() -> bool;
            static fn get_isPlaying_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_isPrepared() -> bool;
            static fn get_isPrepared_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_length() -> f64;
            static fn get_length_Injected(_unity_self: crate::System::IntPtr) -> f64;
            inst fn get_pixelAspectRatioDenominator() -> u32;
            static fn get_pixelAspectRatioDenominator_Injected(_unity_self: crate::System::IntPtr) -> u32;
            inst fn get_pixelAspectRatioNumerator() -> u32;
            static fn get_pixelAspectRatioNumerator_Injected(_unity_self: crate::System::IntPtr) -> u32;
            inst fn get_playOnAwake() -> bool;
            static fn get_playOnAwake_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_playbackSpeed() -> f32;
            static fn get_playbackSpeed_Injected(_unity_self: crate::System::IntPtr) -> f32;
            inst fn get_renderMode() -> crate::UnityEngine::Video::VideoRenderMode;
            static fn get_renderMode_Injected(_unity_self: crate::System::IntPtr) -> crate::UnityEngine::Video::VideoRenderMode;
            inst fn get_sendFrameReadyEvents() -> bool;
            static fn get_sendFrameReadyEvents_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_skipOnDrop() -> bool;
            static fn get_skipOnDrop_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_source() -> crate::UnityEngine::Video::VideoSource;
            static fn get_source_Injected(_unity_self: crate::System::IntPtr) -> crate::UnityEngine::Video::VideoSource;
            inst fn get_targetCamera() -> __il::Gc<crate::UnityEngine::Camera>;
            inst fn get_targetCamera3DLayout() -> crate::UnityEngine::Video::Video3DLayout;
            static fn get_targetCamera3DLayout_Injected(_unity_self: crate::System::IntPtr) -> crate::UnityEngine::Video::Video3DLayout;
            inst fn get_targetCameraAlpha() -> f32;
            static fn get_targetCameraAlpha_Injected(_unity_self: crate::System::IntPtr) -> f32;
            static fn get_targetCamera_Injected(_unity_self: crate::System::IntPtr) -> crate::System::IntPtr;
            inst fn get_targetMaterialProperty() -> __il::Gc<__il::Il2CppString>;
            static fn get_targetMaterialProperty_Injected(_unity_self: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>);
            inst fn get_targetMaterialRenderer() -> __il::Gc<crate::UnityEngine::Renderer>;
            static fn get_targetMaterialRenderer_Injected(_unity_self: crate::System::IntPtr) -> crate::System::IntPtr;
            inst fn get_targetTexture() -> __il::Gc<crate::UnityEngine::RenderTexture>;
            static fn get_targetTexture_Injected(_unity_self: crate::System::IntPtr) -> crate::System::IntPtr;
            inst fn get_texture() -> __il::Gc<crate::UnityEngine::Texture>;
            static fn get_texture_Injected(_unity_self: crate::System::IntPtr) -> crate::System::IntPtr;
            inst fn get_time() -> f64;
            inst fn get_timeReference() -> crate::UnityEngine::Video::VideoTimeReference;
            static fn get_timeReference_Injected(_unity_self: crate::System::IntPtr) -> crate::UnityEngine::Video::VideoTimeReference;
            inst fn get_timeSource() -> crate::UnityEngine::Video::VideoTimeSource;
            static fn get_timeSource_Injected(_unity_self: crate::System::IntPtr) -> crate::UnityEngine::Video::VideoTimeSource;
            inst fn get_timeUpdateMode() -> crate::UnityEngine::Video::VideoTimeUpdateMode;
            static fn get_timeUpdateMode_Injected(_unity_self: crate::System::IntPtr) -> crate::UnityEngine::Video::VideoTimeUpdateMode;
            static fn get_time_Injected(_unity_self: crate::System::IntPtr) -> f64;
            inst fn get_url() -> __il::Gc<__il::Il2CppString>;
            static fn get_url_Injected(_unity_self: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>);
            inst fn get_waitForFirstFrame() -> bool;
            static fn get_waitForFirstFrame_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_width() -> u32;
            static fn get_width_Injected(_unity_self: crate::System::IntPtr) -> u32;
            inst fn remove_clockResyncOccurred(value: __il::Gc<crate::UnityEngine::Video::VideoPlayer_TimeEventHandler>);
            inst fn remove_errorReceived(value: __il::Gc<crate::UnityEngine::Video::VideoPlayer_ErrorEventHandler>);
            inst fn remove_frameDropped(value: __il::Gc<crate::UnityEngine::Video::VideoPlayer_EventHandler>);
            inst fn remove_frameReady(value: __il::Gc<crate::UnityEngine::Video::VideoPlayer_FrameReadyEventHandler>);
            inst fn remove_loopPointReached(value: __il::Gc<crate::UnityEngine::Video::VideoPlayer_EventHandler>);
            inst fn remove_prepareCompleted(value: __il::Gc<crate::UnityEngine::Video::VideoPlayer_EventHandler>);
            inst fn remove_seekCompleted(value: __il::Gc<crate::UnityEngine::Video::VideoPlayer_EventHandler>);
            inst fn remove_started(value: __il::Gc<crate::UnityEngine::Video::VideoPlayer_EventHandler>);
            inst fn set_aspectRatio(value: crate::UnityEngine::Video::VideoAspectRatio);
            static fn set_aspectRatio_Injected(_unity_self: crate::System::IntPtr, value: crate::UnityEngine::Video::VideoAspectRatio);
            inst fn set_audioOutputMode(value: crate::UnityEngine::Video::VideoAudioOutputMode);
            static fn set_audioOutputMode_Injected(_unity_self: crate::System::IntPtr, value: crate::UnityEngine::Video::VideoAudioOutputMode);
            inst fn set_clip(value: __il::Gc<crate::UnityEngine::Video::VideoClip>);
            static fn set_clip_Injected(_unity_self: crate::System::IntPtr, value: crate::System::IntPtr);
            inst fn set_controlledAudioTrackCount(value: u16);
            inst fn set_externalReferenceTime(value: f64);
            static fn set_externalReferenceTime_Injected(_unity_self: crate::System::IntPtr, value: f64);
            inst fn set_frame(value: i64);
            static fn set_frame_Injected(_unity_self: crate::System::IntPtr, value: i64);
            inst fn set_isLooping(value: bool);
            static fn set_isLooping_Injected(_unity_self: crate::System::IntPtr, value: bool);
            inst fn set_playOnAwake(value: bool);
            static fn set_playOnAwake_Injected(_unity_self: crate::System::IntPtr, value: bool);
            inst fn set_playbackSpeed(value: f32);
            static fn set_playbackSpeed_Injected(_unity_self: crate::System::IntPtr, value: f32);
            inst fn set_renderMode(value: crate::UnityEngine::Video::VideoRenderMode);
            static fn set_renderMode_Injected(_unity_self: crate::System::IntPtr, value: crate::UnityEngine::Video::VideoRenderMode);
            inst fn set_sendFrameReadyEvents(value: bool);
            static fn set_sendFrameReadyEvents_Injected(_unity_self: crate::System::IntPtr, value: bool);
            inst fn set_skipOnDrop(value: bool);
            static fn set_skipOnDrop_Injected(_unity_self: crate::System::IntPtr, value: bool);
            inst fn set_source(value: crate::UnityEngine::Video::VideoSource);
            static fn set_source_Injected(_unity_self: crate::System::IntPtr, value: crate::UnityEngine::Video::VideoSource);
            inst fn set_targetCamera(value: __il::Gc<crate::UnityEngine::Camera>);
            inst fn set_targetCamera3DLayout(value: crate::UnityEngine::Video::Video3DLayout);
            static fn set_targetCamera3DLayout_Injected(_unity_self: crate::System::IntPtr, value: crate::UnityEngine::Video::Video3DLayout);
            inst fn set_targetCameraAlpha(value: f32);
            static fn set_targetCameraAlpha_Injected(_unity_self: crate::System::IntPtr, value: f32);
            static fn set_targetCamera_Injected(_unity_self: crate::System::IntPtr, value: crate::System::IntPtr);
            inst fn set_targetMaterialProperty(value: __il::Gc<__il::Il2CppString>);
            static fn set_targetMaterialProperty_Injected(_unity_self: crate::System::IntPtr, value: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>);
            inst fn set_targetMaterialRenderer(value: __il::Gc<crate::UnityEngine::Renderer>);
            static fn set_targetMaterialRenderer_Injected(_unity_self: crate::System::IntPtr, value: crate::System::IntPtr);
            inst fn set_targetTexture(value: __il::Gc<crate::UnityEngine::RenderTexture>);
            static fn set_targetTexture_Injected(_unity_self: crate::System::IntPtr, value: crate::System::IntPtr);
            inst fn set_time(value: f64);
            inst fn set_timeReference(value: crate::UnityEngine::Video::VideoTimeReference);
            static fn set_timeReference_Injected(_unity_self: crate::System::IntPtr, value: crate::UnityEngine::Video::VideoTimeReference);
            inst fn set_timeSource(value: crate::UnityEngine::Video::VideoTimeSource);
            static fn set_timeSource_Injected(_unity_self: crate::System::IntPtr, value: crate::UnityEngine::Video::VideoTimeSource);
            inst fn set_timeUpdateMode(value: crate::UnityEngine::Video::VideoTimeUpdateMode);
            static fn set_timeUpdateMode_Injected(_unity_self: crate::System::IntPtr, value: crate::UnityEngine::Video::VideoTimeUpdateMode);
            static fn set_time_Injected(_unity_self: crate::System::IntPtr, value: f64);
            inst fn set_url(value: __il::Gc<__il::Il2CppString>);
            static fn set_url_Injected(_unity_self: crate::System::IntPtr, value: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>);
            inst fn set_waitForFirstFrame(value: bool);
            static fn set_waitForFirstFrame_Injected(_unity_self: crate::System::IntPtr, value: bool);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Video+VideoPlayer+ErrorEventHandler")]
cordl_type! {
    #[il2cpp("UnityEngine.Video", "VideoPlayer/ErrorEventHandler", feature = "UnityEngine+Video+VideoPlayer+ErrorEventHandler")]
    class VideoPlayer_ErrorEventHandler: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(source: __il::Gc<crate::UnityEngine::Video::VideoPlayer>, message: __il::Gc<__il::Il2CppString>);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Video+VideoPlayer+EventHandler")]
cordl_type! {
    #[il2cpp("UnityEngine.Video", "VideoPlayer/EventHandler", feature = "UnityEngine+Video+VideoPlayer+EventHandler")]
    class VideoPlayer_EventHandler: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(source: __il::Gc<crate::UnityEngine::Video::VideoPlayer>);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Video+VideoPlayer+FrameReadyEventHandler")]
cordl_type! {
    #[il2cpp("UnityEngine.Video", "VideoPlayer/FrameReadyEventHandler", feature = "UnityEngine+Video+VideoPlayer+FrameReadyEventHandler")]
    class VideoPlayer_FrameReadyEventHandler: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(source: __il::Gc<crate::UnityEngine::Video::VideoPlayer>, frameIdx: i64);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Video+VideoPlayer+TimeEventHandler")]
cordl_type! {
    #[il2cpp("UnityEngine.Video", "VideoPlayer/TimeEventHandler", feature = "UnityEngine+Video+VideoPlayer+TimeEventHandler")]
    class VideoPlayer_TimeEventHandler: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(source: __il::Gc<crate::UnityEngine::Video::VideoPlayer>, seconds: f64);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
