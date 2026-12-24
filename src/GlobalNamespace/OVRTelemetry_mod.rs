use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRTelemetry")]
cordl_type! {
    #[il2cpp("", "OVRTelemetry", feature = "OVRTelemetry")]
    class OVRTelemetry: __il::Il2CppObject {
        types {
            #[cfg(feature = "OVRTelemetry+MarkerPoint")]
            pub MarkerPoint = crate::GlobalNamespace::OVRTelemetry_MarkerPoint;
            #[cfg(feature = "OVRTelemetry+MarkersAttribute")]
            pub MarkersAttribute = crate::GlobalNamespace::OVRTelemetry_MarkersAttribute;
            #[cfg(feature = "OVRTelemetry+NullTelemetryClient")]
            pub NullTelemetryClient = crate::GlobalNamespace::OVRTelemetry_NullTelemetryClient;
            #[cfg(feature = "OVRTelemetry+QPLTelemetryClient")]
            pub QPLTelemetryClient = crate::GlobalNamespace::OVRTelemetry_QPLTelemetryClient;
            #[cfg(feature = "OVRTelemetry+TelemetryClient")]
            pub TelemetryClient = crate::GlobalNamespace::OVRTelemetry_TelemetryClient;
        }
        methods {
            static fn AddPlayModeOrigin(marker: crate::GlobalNamespace::OVRTelemetryMarker) -> crate::GlobalNamespace::OVRTelemetryMarker;
            static fn AddSDKVersionAnnotation(marker: crate::GlobalNamespace::OVRTelemetryMarker) -> crate::GlobalNamespace::OVRTelemetryMarker;
            static fn GetPlayModeOrigin() -> __il::Gc<__il::Il2CppString>;
            static fn GetTelemetrySettingString(value: bool) -> __il::Gc<__il::Il2CppString>;
            static fn SendEvent(markerId: i32, result: crate::GlobalNamespace::OVRPlugin_Qpl_ResultType);
            static fn Start(markerId: i32, instanceKey: i32, timestampMs: i64) -> crate::GlobalNamespace::OVRTelemetryMarker;
            static fn get_Client() -> __il::Gc<crate::GlobalNamespace::OVRTelemetry_TelemetryClient>;
            static fn get_IsActive() -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_OVRTelemetry+MarkerPoint")]
cordl_type! {
    #[il2cpp("", "OVRTelemetry/MarkerPoint", feature = "OVRTelemetry+MarkerPoint")]
    struct OVRTelemetry_MarkerPoint {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub _NameHandle_k__BackingField: i32,
        }
        methods {
            inst fn Dispose();
            inst fn _ctor(name: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_NameHandle() -> i32;
        }
    }
}
#[cfg(feature = "cordl_class_OVRTelemetry+MarkersAttribute")]
cordl_type! {
    #[il2cpp("", "OVRTelemetry/MarkersAttribute", feature = "OVRTelemetry+MarkersAttribute")]
    class OVRTelemetry_MarkersAttribute: crate::System::Attribute {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVRTelemetry+NullTelemetryClient")]
cordl_type! {
    #[il2cpp("", "OVRTelemetry/NullTelemetryClient", feature = "OVRTelemetry+NullTelemetryClient")]
    class OVRTelemetry_NullTelemetryClient: crate::GlobalNamespace::OVRTelemetry_TelemetryClient {
        methods {
            virtual(11) fn CreateMarkerHandle(name: __il::Gc<__il::Il2CppString>, nameHandle: __il::ByRefMut<i32>) -> bool;
            virtual(12) fn DestroyMarkerHandle(nameHandle: i32) -> bool;
            virtual(9) fn MarkerAnnotation_Il2CppString1(markerId: i32, annotationKey: __il::Gc<__il::Il2CppString>, annotationValue: __il::Gc<__il::Il2CppString>, instanceKey: i32) = "MarkerAnnotation";
            virtual(8) fn MarkerAnnotation_OVRPlugin_Qpl_Variant0(markerId: i32, key: __il::Gc<__il::Il2CppString>, value: crate::GlobalNamespace::OVRPlugin_Qpl_Variant, instanceKey: i32) = "MarkerAnnotation";
            virtual(10) fn MarkerEnd(markerId: i32, resultTypeId: crate::GlobalNamespace::OVRPlugin_Qpl_ResultType, instanceKey: i32, timestampMs: i64);
            virtual(5) fn MarkerPointCached(markerId: i32, nameHandle: i32, instanceKey: i32, timestampMs: i64);
            virtual(7) fn MarkerPoint_Il2CppObject_i32_i32_i64_1(markerId: i32, name: __il::Gc<__il::Il2CppString>, annotations: __il::Gc<__il::Il2CppObject>, annotationCount: i32, instanceKey: i32, timestampMs: i64) = "MarkerPoint";
            virtual(6) fn MarkerPoint_i32_i64_0(markerId: i32, name: __il::Gc<__il::Il2CppString>, instanceKey: i32, timestampMs: i64) = "MarkerPoint";
            virtual(4) fn MarkerStart(markerId: i32, instanceKey: i32, timestampMs: i64, joinId: __il::Gc<__il::Il2CppString>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVRTelemetry+QPLTelemetryClient")]
cordl_type! {
    #[il2cpp("", "OVRTelemetry/QPLTelemetryClient", feature = "OVRTelemetry+QPLTelemetryClient")]
    class OVRTelemetry_QPLTelemetryClient: crate::GlobalNamespace::OVRTelemetry_TelemetryClient {
        methods {
            virtual(11) fn CreateMarkerHandle(name: __il::Gc<__il::Il2CppString>, nameHandle: __il::ByRefMut<i32>) -> bool;
            virtual(12) fn DestroyMarkerHandle(nameHandle: i32) -> bool;
            virtual(9) fn MarkerAnnotation_Il2CppString0(markerId: i32, annotationKey: __il::Gc<__il::Il2CppString>, annotationValue: __il::Gc<__il::Il2CppString>, instanceKey: i32) = "MarkerAnnotation";
            virtual(8) fn MarkerAnnotation_OVRPlugin_Qpl_Variant1(markerId: i32, key: __il::Gc<__il::Il2CppString>, value: crate::GlobalNamespace::OVRPlugin_Qpl_Variant, instanceKey: i32) = "MarkerAnnotation";
            virtual(10) fn MarkerEnd(markerId: i32, resultTypeId: crate::GlobalNamespace::OVRPlugin_Qpl_ResultType, instanceKey: i32, timestampMs: i64);
            virtual(5) fn MarkerPointCached(markerId: i32, nameHandle: i32, instanceKey: i32, timestampMs: i64);
            virtual(7) fn MarkerPoint_Il2CppObject_i32_i32_i64_1(markerId: i32, name: __il::Gc<__il::Il2CppString>, annotations: __il::Gc<__il::Il2CppObject>, annotationCount: i32, instanceKey: i32, timestampMs: i64) = "MarkerPoint";
            virtual(6) fn MarkerPoint_i32_i64_0(markerId: i32, name: __il::Gc<__il::Il2CppString>, instanceKey: i32, timestampMs: i64) = "MarkerPoint";
            virtual(4) fn MarkerStart(markerId: i32, instanceKey: i32, timestampMs: i64, joinId: __il::Gc<__il::Il2CppString>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVRTelemetry+TelemetryClient")]
cordl_type! {
    #[il2cpp("", "OVRTelemetry/TelemetryClient", feature = "OVRTelemetry+TelemetryClient")]
    class OVRTelemetry_TelemetryClient: __il::Il2CppObject, contract = OVRTelemetry_TelemetryClient_Methods {
        methods {
            abstract(11) fn CreateMarkerHandle(name: __il::Gc<__il::Il2CppString>, nameHandle: __il::ByRefMut<i32>) -> bool;
            abstract(12) fn DestroyMarkerHandle(nameHandle: i32) -> bool;
            inst fn MarkerAnnotation_Il2CppObject_i32_5(markerId: i32, annotationKey: __il::Gc<__il::Il2CppString>, annotationValues: __il::Gc<__il::Il2CppObject>, count: i32, instanceKey: i32) = "MarkerAnnotation";
            inst fn MarkerAnnotation_Il2CppObject_i32_6(markerId: i32, annotationKey: __il::Gc<__il::Il2CppString>, annotationValues: __il::Gc<__il::Il2CppObject>, count: i32, instanceKey: i32) = "MarkerAnnotation";
            inst fn MarkerAnnotation_Il2CppObject_i32_7(markerId: i32, annotationKey: __il::Gc<__il::Il2CppString>, annotationValues: __il::Gc<__il::Il2CppObject>, count: i32, instanceKey: i32) = "MarkerAnnotation";
            inst fn MarkerAnnotation_Il2CppObject_i32_8(markerId: i32, annotationKey: __il::Gc<__il::Il2CppString>, annotationValues: __il::Gc<__il::Il2CppObject>, count: i32, instanceKey: i32) = "MarkerAnnotation";
            abstract(9) fn MarkerAnnotation_Il2CppString1(markerId: i32, annotationKey: __il::Gc<__il::Il2CppString>, annotationValue: __il::Gc<__il::Il2CppString>, instanceKey: i32) = "MarkerAnnotation";
            abstract(8) fn MarkerAnnotation_OVRPlugin_Qpl_Variant0(markerId: i32, key: __il::Gc<__il::Il2CppString>, value: crate::GlobalNamespace::OVRPlugin_Qpl_Variant, instanceKey: i32) = "MarkerAnnotation";
            inst fn MarkerAnnotation__cordl_bool2(markerId: i32, annotationKey: __il::Gc<__il::Il2CppString>, annotationValue: bool, instanceKey: i32) = "MarkerAnnotation";
            inst fn MarkerAnnotation_f64_4(markerId: i32, annotationKey: __il::Gc<__il::Il2CppString>, annotationValue: f64, instanceKey: i32) = "MarkerAnnotation";
            inst fn MarkerAnnotation_i64_3(markerId: i32, annotationKey: __il::Gc<__il::Il2CppString>, annotationValue: i64, instanceKey: i32) = "MarkerAnnotation";
            abstract(10) fn MarkerEnd(markerId: i32, resultTypeId: crate::GlobalNamespace::OVRPlugin_Qpl_ResultType, instanceKey: i32, timestampMs: i64);
            abstract(5) fn MarkerPointCached(markerId: i32, nameHandle: i32, instanceKey: i32, timestampMs: i64);
            abstract(7) fn MarkerPoint_Il2CppObject_i32_i32_i64_1(markerId: i32, name: __il::Gc<__il::Il2CppString>, annotations: __il::Gc<__il::Il2CppObject>, annotationCount: i32, instanceKey: i32, timestampMs: i64) = "MarkerPoint";
            abstract(6) fn MarkerPoint_i32_i64_0(markerId: i32, name: __il::Gc<__il::Il2CppString>, instanceKey: i32, timestampMs: i64) = "MarkerPoint";
            abstract(4) fn MarkerStart(markerId: i32, instanceKey: i32, timestampMs: i64, joinId: __il::Gc<__il::Il2CppString>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
