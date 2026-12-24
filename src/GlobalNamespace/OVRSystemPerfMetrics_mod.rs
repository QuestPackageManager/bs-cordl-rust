use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRSystemPerfMetrics")]
cordl_type! {
    #[il2cpp("", "OVRSystemPerfMetrics", feature = "OVRSystemPerfMetrics")]
    class OVRSystemPerfMetrics: __il::Il2CppObject {
        consts {
            MaxBufferLength: i32 = 65536i32;
            MaxMessageLength: i32 = 65532i32;
            PayloadTypeMetrics: i32 = 100i32;
            TcpListeningPort: i32 = 32419i32;
        }
        types {
            #[cfg(feature = "OVRSystemPerfMetrics+OVRSystemPerfMetricsTcpServer")]
            pub OVRSystemPerfMetricsTcpServer = crate::GlobalNamespace::OVRSystemPerfMetrics_OVRSystemPerfMetricsTcpServer;
            #[cfg(feature = "OVRSystemPerfMetrics+PerfMetrics")]
            pub PerfMetrics = crate::GlobalNamespace::OVRSystemPerfMetrics_PerfMetrics;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVRSystemPerfMetrics+OVRSystemPerfMetricsTcpServer")]
cordl_type! {
    #[il2cpp("", "OVRSystemPerfMetrics/OVRSystemPerfMetricsTcpServer", feature = "OVRSystemPerfMetrics+OVRSystemPerfMetricsTcpServer")]
    class OVRSystemPerfMetrics_OVRSystemPerfMetricsTcpServer: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub tcpServer: __il::Gc<crate::GlobalNamespace::OVRNetwork_OVRNetworkTcpServer>,
            pub listeningPort: i32,
        }
        methods {
            inst fn GatherPerfMetrics() -> __il::Gc<crate::GlobalNamespace::OVRSystemPerfMetrics_PerfMetrics>;
            ctor fn New();
            inst fn OnDisable();
            inst fn OnEnable();
            inst fn Update();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVRSystemPerfMetrics+PerfMetrics")]
cordl_type! {
    #[il2cpp("", "OVRSystemPerfMetrics/PerfMetrics", feature = "OVRSystemPerfMetrics+PerfMetrics")]
    class OVRSystemPerfMetrics_PerfMetrics: __il::Il2CppObject {
        fields {
            pub frameCount: i32,
            pub frameTime: f32,
            pub deltaFrameTime: f32,
            pub appCpuTime_IsValid: bool,
            pub appCpuTime: f32,
            pub appGpuTime_IsValid: bool,
            pub appGpuTime: f32,
            pub compositorCpuTime_IsValid: bool,
            pub compositorCpuTime: f32,
            pub compositorGpuTime_IsValid: bool,
            pub compositorGpuTime: f32,
            pub compositorDroppedFrameCount_IsValid: bool,
            pub compositorDroppedFrameCount: i32,
            pub compositorSpaceWarpMode_IsValid: bool,
            pub compositorSpaceWarpMode: i32,
            pub systemGpuUtilPercentage_IsValid: bool,
            pub systemGpuUtilPercentage: f32,
            pub systemCpuUtilAveragePercentage_IsValid: bool,
            pub systemCpuUtilAveragePercentage: f32,
            pub systemCpuUtilWorstPercentage_IsValid: bool,
            pub systemCpuUtilWorstPercentage: f32,
            pub deviceCpuClockFrequencyInMHz_IsValid: bool,
            pub deviceCpuClockFrequencyInMHz: f32,
            pub deviceGpuClockFrequencyInMHz_IsValid: bool,
            pub deviceGpuClockFrequencyInMHz: f32,
            pub deviceCpuClockLevel_IsValid: bool,
            pub deviceCpuClockLevel: i32,
            pub deviceGpuClockLevel_IsValid: bool,
            pub deviceGpuClockLevel: i32,
            pub deviceCpuCoreUtilPercentage_IsValid: __il::Gc<__il::Il2CppArray<bool>>,
            pub deviceCpuCoreUtilPercentage: __il::Gc<__il::Il2CppArray<f32>>,
        }
        methods {
            inst fn LoadFromJSON(json: __il::Gc<__il::Il2CppString>) -> bool;
            ctor fn New();
            inst fn ToJSON() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor() = ".ctor";
        }
    }
}
