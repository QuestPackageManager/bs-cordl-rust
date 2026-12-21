use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Haptics+Ffi")]
cordl_type! {
    #[il2cpp("Oculus.Haptics", "Ffi", feature = "Oculus+Haptics+Ffi")]
    class Ffi: __il::Il2CppObject {
        consts {
            InvalidId: i32 = -1i32;
            NativeLibName: &'static str = "haptics_sdk";
        }
        types {
            #[cfg(feature = "Oculus+Haptics+Ffi+Controller")]
            pub Controller = crate::Oculus::Haptics::Ffi_Controller;
            #[cfg(feature = "Oculus+Haptics+Ffi+HapticsSdkPlayCallback")]
            pub HapticsSdkPlayCallback = crate::Oculus::Haptics::Ffi_HapticsSdkPlayCallback;
            #[cfg(feature = "Oculus+Haptics+Ffi+LogCallback")]
            pub LogCallback = crate::Oculus::Haptics::Ffi_LogCallback;
            #[cfg(feature = "Oculus+Haptics+Ffi+LogLevel")]
            pub LogLevel = crate::Oculus::Haptics::Ffi_LogLevel;
            #[cfg(feature = "Oculus+Haptics+Ffi+NullBackendStatistics")]
            pub NullBackendStatistics = crate::Oculus::Haptics::Ffi_NullBackendStatistics;
            #[cfg(feature = "Oculus+Haptics+Ffi+Result")]
            pub Result = crate::Oculus::Haptics::Ffi_Result;
            #[cfg(feature = "Oculus+Haptics+Ffi+SdkVersion")]
            pub SdkVersion = crate::Oculus::Haptics::Ffi_SdkVersion;
        }
        methods {
            static fn Failed(result: crate::Oculus::Haptics::Ffi_Result) -> bool;
            ctor fn New();
            static fn Succeeded(result: crate::Oculus::Haptics::Ffi_Result) -> bool;
            inst fn _ctor() = ".ctor";
            static fn clip_duration(clipId: i32, clip_duration: __il::ByRefMut<f32>) -> crate::Oculus::Haptics::Ffi_Result;
            static fn create_player(player_id: __il::ByRefMut<i32>) -> crate::Oculus::Haptics::Ffi_Result;
            static fn error_message() -> __il::Gc<__il::Il2CppString>;
            static fn get_null_backend_statistics() -> crate::Oculus::Haptics::Ffi_NullBackendStatistics;
            static fn haptics_sdk_error_message() -> crate::System::IntPtr;
            static fn haptics_sdk_error_message_length() -> i32;
            static fn initialize_logging(logCallback: __il::Gc<crate::Oculus::Haptics::Ffi_LogCallback>) -> crate::Oculus::Haptics::Ffi_Result;
            static fn initialize_with_callback_backend(context: crate::System::IntPtr, playCallback: __il::Gc<crate::Oculus::Haptics::Ffi_HapticsSdkPlayCallback>) -> crate::Oculus::Haptics::Ffi_Result;
            static fn initialize_with_null_backend() -> crate::Oculus::Haptics::Ffi_Result;
            static fn initialize_with_ovr_plugin(game_engine_name: __il::Gc<__il::Il2CppString>, game_engine_version: __il::Gc<__il::Il2CppString>, game_engine_haptics_sdk_version: __il::Gc<__il::Il2CppString>) -> crate::Oculus::Haptics::Ffi_Result;
            static fn initialize_with_ovr_plugin_bytes(game_engine_name: __il::Gc<__il::Il2CppArray<u8>>, game_engine_version: __il::Gc<__il::Il2CppArray<u8>>, game_engine_haptics_sdk_version: __il::Gc<__il::Il2CppArray<u8>>) -> crate::Oculus::Haptics::Ffi_Result;
            static fn initialized(initialized: __il::ByRefMut<bool>) -> crate::Oculus::Haptics::Ffi_Result;
            static fn load_clip(data: __il::Gc<__il::Il2CppString>, clip_id_out: __il::ByRefMut<i32>) -> crate::Oculus::Haptics::Ffi_Result;
            static fn load_clip_bytes(data: __il::Gc<__il::Il2CppArray<u8>>, data_length: u32, clip_id_out: __il::ByRefMut<i32>) -> crate::Oculus::Haptics::Ffi_Result;
            static fn player_amplitude(playerId: i32, amplitude: __il::ByRefMut<f32>) -> crate::Oculus::Haptics::Ffi_Result;
            static fn player_frequency_shift(playerId: i32, frequency_shift: __il::ByRefMut<f32>) -> crate::Oculus::Haptics::Ffi_Result;
            static fn player_looping_enabled(playerId: i32, looping_enabled: __il::ByRefMut<bool>) -> crate::Oculus::Haptics::Ffi_Result;
            static fn player_pause(playerId: i32) -> crate::Oculus::Haptics::Ffi_Result;
            static fn player_play(playerId: i32, controller: crate::Oculus::Haptics::Ffi_Controller) -> crate::Oculus::Haptics::Ffi_Result;
            static fn player_priority(playerId: i32, priority: __il::ByRefMut<u32>) -> crate::Oculus::Haptics::Ffi_Result;
            static fn player_resume(playerId: i32) -> crate::Oculus::Haptics::Ffi_Result;
            static fn player_seek(playerId: i32, _cordl_time: f32) -> crate::Oculus::Haptics::Ffi_Result;
            static fn player_set_amplitude(playerId: i32, amplitude: f32) -> crate::Oculus::Haptics::Ffi_Result;
            static fn player_set_clip(playerId: i32, clipId: i32) -> crate::Oculus::Haptics::Ffi_Result;
            static fn player_set_frequency_shift(playerId: i32, amount: f32) -> crate::Oculus::Haptics::Ffi_Result;
            static fn player_set_looping_enabled(playerId: i32, enabled: bool) -> crate::Oculus::Haptics::Ffi_Result;
            static fn player_set_priority(playerId: i32, priority: u32) -> crate::Oculus::Haptics::Ffi_Result;
            static fn player_stop(playerId: i32) -> crate::Oculus::Haptics::Ffi_Result;
            static fn release_clip(clipId: i32) -> crate::Oculus::Haptics::Ffi_Result;
            static fn release_player(playerId: i32) -> crate::Oculus::Haptics::Ffi_Result;
            static fn set_suspended(suspended: bool) -> crate::Oculus::Haptics::Ffi_Result;
            static fn uninitialize() -> crate::Oculus::Haptics::Ffi_Result;
            static fn version() -> crate::Oculus::Haptics::Ffi_SdkVersion;
        }
    }
}
#[cfg(feature = "cordl_class_Oculus+Haptics+Ffi+Controller")]
cordl_type! {
    #[il2cpp("Oculus.Haptics", "Ffi/Controller")]
    enum Ffi_Controller: i32 {
        Both = 2i32,
        Left = 0i32,
        Right = 1i32,
    }
}
#[cfg(feature = "cordl_class_Oculus+Haptics+Ffi+HapticsSdkPlayCallback")]
cordl_type! {
    #[il2cpp("Oculus.Haptics", "Ffi/HapticsSdkPlayCallback", feature = "Oculus+Haptics+Ffi+HapticsSdkPlayCallback")]
    class Ffi_HapticsSdkPlayCallback: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(context: crate::System::IntPtr, controller: crate::Oculus::Haptics::Ffi_Controller, duration: f32, amplitude: f32, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke(context: crate::System::IntPtr, controller: crate::Oculus::Haptics::Ffi_Controller, duration: f32, amplitude: f32);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Oculus+Haptics+Ffi+LogCallback")]
cordl_type! {
    #[il2cpp("Oculus.Haptics", "Ffi/LogCallback", feature = "Oculus+Haptics+Ffi+LogCallback")]
    class Ffi_LogCallback: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(level: crate::Oculus::Haptics::Ffi_LogLevel, message: __il::Gc<__il::Il2CppString>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke(level: crate::Oculus::Haptics::Ffi_LogLevel, message: __il::Gc<__il::Il2CppString>);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Oculus+Haptics+Ffi+LogLevel")]
cordl_type! {
    #[il2cpp("Oculus.Haptics", "Ffi/LogLevel")]
    enum Ffi_LogLevel: i32 {
        Debug = 1i32,
        Error = 4i32,
        Info = 2i32,
        Trace = 0i32,
        Warn = 3i32,
    }
}
#[cfg(feature = "cordl_class_Oculus+Haptics+Ffi+NullBackendStatistics")]
cordl_type! {
    #[il2cpp("Oculus.Haptics", "Ffi/NullBackendStatistics", feature = "Oculus+Haptics+Ffi+NullBackendStatistics")]
    struct Ffi_NullBackendStatistics {
        fields {
            pub stream_count: i64,
            pub play_call_count: i64,
        }
    }
}
#[cfg(feature = "cordl_class_Oculus+Haptics+Ffi+Result")]
cordl_type! {
    #[il2cpp("Oculus.Haptics", "Ffi/Result")]
    enum Ffi_Result: i32 {
        ClipIdInvalid = -9i32,
        CreatePlayerFailed = -8i32,
        Error = -1i32,
        InstanceAlreadyInitialized = -3i32,
        InstanceAlreadyUninitialized = -4i32,
        InstanceInitializationFailed = -2i32,
        InstanceNotInitialized = -5i32,
        InvalidPlayCallbackPointer = -15i32,
        InvalidUtf8 = -6i32,
        LoadClipFailed = -7i32,
        NoClipLoaded = -14i32,
        PlayerIdInvalid = -10i32,
        PlayerInvalidAmplitude = -11i32,
        PlayerInvalidFrequencyShift = -12i32,
        PlayerInvalidPriority = -13i32,
        PlayerInvalidSeekPosition = -16i32,
        Success = 0i32,
    }
}
#[cfg(feature = "cordl_class_Oculus+Haptics+Ffi+SdkVersion")]
cordl_type! {
    #[il2cpp("Oculus.Haptics", "Ffi/SdkVersion", feature = "Oculus+Haptics+Ffi+SdkVersion")]
    struct Ffi_SdkVersion {
        fields {
            pub major: u16,
            pub minor: u16,
            pub patch: u16,
        }
    }
}
