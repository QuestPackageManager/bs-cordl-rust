use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+Samples+Telemetry+SampleTelemetryEvents")]
cordl_type! {
    #[il2cpp("Meta.XR.Samples.Telemetry", "SampleTelemetryEvents", feature = "Meta+XR+Samples+Telemetry+SampleTelemetryEvents")]
    class SampleTelemetryEvents: __il::Il2CppObject {
        types {
            #[cfg(feature = "Meta+XR+Samples+Telemetry+SampleTelemetryEvents+AnnotationTypes")]
            pub AnnotationTypes = crate::Meta::XR::Samples::Telemetry::SampleTelemetryEvents_AnnotationTypes;
            #[cfg(feature = "Meta+XR+Samples+Telemetry+SampleTelemetryEvents+EventTypes")]
            pub EventTypes = crate::Meta::XR::Samples::Telemetry::SampleTelemetryEvents_EventTypes;
        }
    }
}
#[cfg(feature = "cordl_class_Meta+XR+Samples+Telemetry+SampleTelemetryEvents+AnnotationTypes")]
cordl_type! {
    #[il2cpp("Meta.XR.Samples.Telemetry", "SampleTelemetryEvents/AnnotationTypes", feature = "Meta+XR+Samples+Telemetry+SampleTelemetryEvents+AnnotationTypes")]
    class SampleTelemetryEvents_AnnotationTypes: __il::Il2CppObject {
        consts {
            BuildTarget: &'static str = "BuildTarget";
            InEditor: &'static str = "InEditor";
            RuntimePlatform: &'static str = "RuntimePlatform";
            Sample: &'static str = "Sample";
            TimeSinceEditorStart: &'static str = "TimeSinceEditorStart";
            TimeSpent: &'static str = "TimeSpent";
        }
    }
}
#[cfg(feature = "cordl_class_Meta+XR+Samples+Telemetry+SampleTelemetryEvents+EventTypes")]
cordl_type! {
    #[il2cpp("Meta.XR.Samples.Telemetry", "SampleTelemetryEvents/EventTypes", feature = "Meta+XR+Samples+Telemetry+SampleTelemetryEvents+EventTypes")]
    class SampleTelemetryEvents_EventTypes: __il::Il2CppObject {
        consts {
            Close: i32 = 163056880i32;
            Open: i32 = 163055403i32;
            Run: i32 = 163061602i32;
        }
    }
}
