use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OvrToolMetrics")]
cordl_type! {
    #[il2cpp("", "OvrToolMetrics", feature = "OvrToolMetrics")]
    class OvrToolMetrics: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub _metricsTool: __il::Gc<crate::GlobalNamespace::OVRMetricsToolSDK>,
            pub _metrics: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub _sample: __il::Gc<__il::Il2CppArray<i64>>,
            pub _samples: __il::Gc<crate::System::Collections::Generic::List_1<i64>>,
        }
        methods {
            inst fn CaptureFrame();
            inst fn Dispose();
            inst fn GenerateListReport() -> __il::Gc<__il::Il2CppString>;
            inst fn GenerateTableReport() -> __il::Gc<__il::Il2CppString>;
            ctor fn New(metricsTool: __il::Gc<crate::GlobalNamespace::OVRMetricsToolSDK>, initialFrameCapacity: i32);
            static fn RecordMetrics(initialFrameCapacity: i32) -> __il::Gc<crate::GlobalNamespace::OvrToolMetrics>;
            inst fn _ctor(metricsTool: __il::Gc<crate::GlobalNamespace::OVRMetricsToolSDK>, initialFrameCapacity: i32) = ".ctor";
        }
    }
}
