use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRMetricsToolSDK")]
cordl_type! {
    #[il2cpp("", "OVRMetricsToolSDK", feature = "OVRMetricsToolSDK")]
    class OVRMetricsToolSDK: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        types {
            #[cfg(feature = "OVRMetricsToolSDK+MetricsSnapshot")]
            pub MetricsSnapshot = crate::GlobalNamespace::OVRMetricsToolSDK_MetricsSnapshot;
        }
        methods {
            inst fn AppendCsvDebugString(debugString: __il::Gc<__il::Il2CppString>) -> bool;
            inst fn Awake();
            inst fn EnterVrMode();
            inst fn GetLatestMetricsSnapshot() -> crate::System::Nullable_1<crate::GlobalNamespace::OVRMetricsToolSDK_MetricsSnapshot>;
            static fn Initialize();
            inst fn LeaveVrMode();
            ctor fn New();
            inst fn OnApplicationPause(pause: bool);
            inst fn OnDestroy();
            inst fn SetOverlayDebugString(debugString: __il::Gc<__il::Il2CppString>) -> bool;
            inst fn Shutdown();
            inst fn _ctor() = ".ctor";
            static fn get_Instance() -> __il::Gc<crate::GlobalNamespace::OVRMetricsToolSDK>;
            static fn ovrMetricsTool_AppendCsvDebugString(debugString: __il::Gc<__il::Il2CppString>) -> bool;
            static fn ovrMetricsTool_EnterVrMode() -> bool;
            static fn ovrMetricsTool_GetLatestEventJson() -> __il::Gc<__il::Il2CppString>;
            static fn ovrMetricsTool_Initialize(jvm: crate::System::IntPtr, jni: crate::System::IntPtr, context: crate::System::IntPtr) -> bool;
            static fn ovrMetricsTool_LeaveVrMode() -> bool;
            static fn ovrMetricsTool_SetOverlayDebugString(debugString: __il::Gc<__il::Il2CppString>) -> bool;
            static fn ovrMetricsTool_Shutdown() -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_OVRMetricsToolSDK+MetricsSnapshot")]
cordl_type! {
    #[il2cpp("", "OVRMetricsToolSDK/MetricsSnapshot", feature = "OVRMetricsToolSDK+MetricsSnapshot")]
    struct OVRMetricsToolSDK_MetricsSnapshot {
        fields {
            pub _cordl_time: i64,
            pub available_memory_MB: i32,
            pub app_pss_MB: i32,
            pub battery_level_percentage: i32,
            pub battery_temperature_celcius: i32,
            pub battery_current_now_milliamps: i32,
            pub sensor_temperature_celcius: i32,
            pub power_current: i32,
            pub power_level_state: i32,
            pub power_voltage: i32,
            pub power_wattage: i32,
            pub cpu_level: i32,
            pub gpu_level: i32,
            pub cpu_frequency_MHz: i32,
            pub gpu_frequency_MHz: i32,
            pub mem_frequency_MHz: i32,
            pub minimum_vsyncs: i32,
            pub extra_latency_mode: i32,
            pub average_frame_rate: i32,
            pub display_refresh_rate: i32,
            pub average_prediction_milliseconds: i32,
            pub screen_tear_count: i32,
            pub early_frame_count: i32,
            pub stale_frame_count: i32,
            pub maximum_rotational_speed_degrees_per_second: i32,
            pub foveation_level: i32,
            pub eye_buffer_width: i32,
            pub eye_buffer_height: i32,
            pub app_gpu_time_microseconds: i32,
            pub timewarp_gpu_time_microseconds: i32,
            pub guardian_gpu_time_microseconds: i32,
            pub cpu_utilization_percentage: i32,
            pub cpu_utilization_percentage_core0: i32,
            pub cpu_utilization_percentage_core1: i32,
            pub cpu_utilization_percentage_core2: i32,
            pub cpu_utilization_percentage_core3: i32,
            pub cpu_utilization_percentage_core4: i32,
            pub cpu_utilization_percentage_core5: i32,
            pub cpu_utilization_percentage_core6: i32,
            pub cpu_utilization_percentage_core7: i32,
            pub gpu_utilization_percentage: i32,
            pub spacewarp_motion_vector_type: i32,
            pub spacewarped_frames_per_second: i32,
            pub app_vss_MB: i32,
            pub app_rss_MB: i32,
            pub app_dalvik_pss_MB: i32,
            pub app_private_dirty_MB: i32,
            pub app_private_clean_MB: i32,
            pub app_uss_MB: i32,
            pub stale_frames_consecutive: i32,
            pub avg_vertices_per_frame: i32,
            pub avg_fill_percentage: i32,
            pub avg_inst_per_frag: i32,
            pub avg_inst_per_vert: i32,
            pub avg_textures_per_frag: i32,
            pub percent_time_shading_frags: i32,
            pub percent_time_shading_verts: i32,
            pub percent_time_compute: i32,
            pub percent_vertex_fetch_stall: i32,
            pub percent_texture_fetch_stall: i32,
            pub percent_texture_l1_miss: i32,
            pub percent_texture_l2_miss: i32,
            pub percent_texture_nearest_filtered: i32,
            pub percent_texture_linear_filtered: i32,
            pub percent_texture_anisotropic_filtered: i32,
            pub vrshell_average_frame_rate: i32,
            pub vrshell_gpu_time_microseconds: i32,
            pub vrshell_and_guardian_gpu_time_microseconds: i32,
        }
    }
}
