use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRSampledEventSender")]
cordl_type! {
    #[il2cpp("", "OVRSampledEventSender", feature = "OVRSampledEventSender")]
    class OVRSampledEventSender: __il::Il2CppObject {
        fields {
            pub _marker: crate::GlobalNamespace::OVRTelemetryMarker,
            pub _shouldSend: bool,
            pub _recordChance: f32,
            pub _markerId: i32,
            pub _addAnnotationsFunc: __il::Gc<crate::System::Func_2<crate::GlobalNamespace::OVRTelemetryMarker, crate::GlobalNamespace::OVRTelemetryMarker>>,
        }
        methods {
            ctor fn New(markerId: i32, recordRecordChance: f32, addAnnotationsFunc: __il::Gc<crate::System::Func_2<crate::GlobalNamespace::OVRTelemetryMarker, crate::GlobalNamespace::OVRTelemetryMarker>>);
            inst fn Send();
            static fn ShouldSendEvent(chance: f32) -> bool;
            inst fn Start();
            inst fn _ctor(markerId: i32, recordRecordChance: f32, addAnnotationsFunc: __il::Gc<crate::System::Func_2<crate::GlobalNamespace::OVRTelemetryMarker, crate::GlobalNamespace::OVRTelemetryMarker>>) = ".ctor";
        }
    }
}
