use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRTelemetryMarker")]
cordl_type! {
    #[il2cpp("", "OVRTelemetryMarker", feature = "OVRTelemetryMarker")]
    struct OVRTelemetryMarker {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub _State_k__BackingField: crate::GlobalNamespace::OVRTelemetryMarker_OVRTelemetryMarkerState,
            pub _MarkerId_k__BackingField: i32,
            pub _InstanceKey_k__BackingField: i32,
            pub _client: __il::Gc<crate::GlobalNamespace::OVRTelemetry_TelemetryClient>,
        }
        consts {
            TelemetryEnabledKey: &'static str = "OVRTelemetry.TelemetryEnabled";
        }
        types {
            #[cfg(feature = "OVRTelemetryMarker+OVRTelemetryMarkerState")]
            pub OVRTelemetryMarkerState = crate::GlobalNamespace::OVRTelemetryMarker_OVRTelemetryMarkerState;
        }
        methods {
            inst fn AddAnnotationIfNotNullOrEmpty(annotationKey: __il::Gc<__il::Il2CppString>, annotationValue: __il::Gc<__il::Il2CppString>, eAnnotationType: crate::GlobalNamespace::OVRTelemetryConstants_Editor_AnnotationVariant) -> crate::GlobalNamespace::OVRTelemetryMarker;
            inst fn AddAnnotation_Il2CppObject_i32_OVRTelemetryConstants_Editor_AnnotationVariant11(annotationKey: __il::Gc<__il::Il2CppString>, annotationValues: __il::Gc<__il::Il2CppObject>, count: i32, eAnnotationType: crate::GlobalNamespace::OVRTelemetryConstants_Editor_AnnotationVariant) -> crate::GlobalNamespace::OVRTelemetryMarker = "AddAnnotation";
            inst fn AddAnnotation_Il2CppObject_i32_OVRTelemetryConstants_Editor_AnnotationVariant4(annotationKey: __il::Gc<__il::Il2CppString>, annotationValues: __il::Gc<__il::Il2CppObject>, count: i32, eAnnotationType: crate::GlobalNamespace::OVRTelemetryConstants_Editor_AnnotationVariant) -> crate::GlobalNamespace::OVRTelemetryMarker = "AddAnnotation";
            inst fn AddAnnotation_Il2CppObject_i32_OVRTelemetryConstants_Editor_AnnotationVariant6(annotationKey: __il::Gc<__il::Il2CppString>, annotationValues: __il::Gc<__il::Il2CppObject>, count: i32, eAnnotationType: crate::GlobalNamespace::OVRTelemetryConstants_Editor_AnnotationVariant) -> crate::GlobalNamespace::OVRTelemetryMarker = "AddAnnotation";
            inst fn AddAnnotation_Il2CppObject_i32_OVRTelemetryConstants_Editor_AnnotationVariant9(annotationKey: __il::Gc<__il::Il2CppString>, annotationValues: __il::Gc<__il::Il2CppObject>, count: i32, eAnnotationType: crate::GlobalNamespace::OVRTelemetryConstants_Editor_AnnotationVariant) -> crate::GlobalNamespace::OVRTelemetryMarker = "AddAnnotation";
            inst fn AddAnnotation_Il2CppString_OVRTelemetryConstants_Editor_AnnotationVariant0(annotationKey: __il::Gc<__il::Il2CppString>, annotationValue: __il::Gc<__il::Il2CppString>, eAnnotationType: crate::GlobalNamespace::OVRTelemetryConstants_Editor_AnnotationVariant) -> crate::GlobalNamespace::OVRTelemetryMarker = "AddAnnotation";
            inst fn AddAnnotation_ReadOnlySpan_1_OVRTelemetryConstants_Editor_AnnotationVariant10(annotationKey: __il::Gc<__il::Il2CppString>, annotationValues: crate::System::ReadOnlySpan_1<crate::GlobalNamespace::OVRPlugin_Bool>, eAnnotationType: crate::GlobalNamespace::OVRTelemetryConstants_Editor_AnnotationVariant) -> crate::GlobalNamespace::OVRTelemetryMarker = "AddAnnotation";
            inst fn AddAnnotation_ReadOnlySpan_1_OVRTelemetryConstants_Editor_AnnotationVariant5(annotationKey: __il::Gc<__il::Il2CppString>, annotationValues: crate::System::ReadOnlySpan_1<i64>, eAnnotationType: crate::GlobalNamespace::OVRTelemetryConstants_Editor_AnnotationVariant) -> crate::GlobalNamespace::OVRTelemetryMarker = "AddAnnotation";
            inst fn AddAnnotation_ReadOnlySpan_1_OVRTelemetryConstants_Editor_AnnotationVariant7<T>(annotationKey: __il::Gc<__il::Il2CppString>, annotationValues: crate::System::ReadOnlySpan_1<T>, eAnnotationType: crate::GlobalNamespace::OVRTelemetryConstants_Editor_AnnotationVariant) -> crate::GlobalNamespace::OVRTelemetryMarker = "AddAnnotation";
            inst fn AddAnnotation_ReadOnlySpan_1_OVRTelemetryConstants_Editor_AnnotationVariant8(annotationKey: __il::Gc<__il::Il2CppString>, annotationValues: crate::System::ReadOnlySpan_1<f64>, eAnnotationType: crate::GlobalNamespace::OVRTelemetryConstants_Editor_AnnotationVariant) -> crate::GlobalNamespace::OVRTelemetryMarker = "AddAnnotation";
            inst fn AddAnnotation__cordl_bool_OVRTelemetryConstants_Editor_AnnotationVariant1(annotationKey: __il::Gc<__il::Il2CppString>, annotationValue: bool, eAnnotationType: crate::GlobalNamespace::OVRTelemetryConstants_Editor_AnnotationVariant) -> crate::GlobalNamespace::OVRTelemetryMarker = "AddAnnotation";
            inst fn AddAnnotation_f64_OVRTelemetryConstants_Editor_AnnotationVariant2(annotationKey: __il::Gc<__il::Il2CppString>, annotationValue: f64, eAnnotationType: crate::GlobalNamespace::OVRTelemetryConstants_Editor_AnnotationVariant) -> crate::GlobalNamespace::OVRTelemetryMarker = "AddAnnotation";
            inst fn AddAnnotation_i64_OVRTelemetryConstants_Editor_AnnotationVariant3(annotationKey: __il::Gc<__il::Il2CppString>, annotationValue: i64, eAnnotationType: crate::GlobalNamespace::OVRTelemetryConstants_Editor_AnnotationVariant) -> crate::GlobalNamespace::OVRTelemetryMarker = "AddAnnotation";
            inst fn AddPoint_Il2CppString1(name: __il::Gc<__il::Il2CppString>) -> crate::GlobalNamespace::OVRTelemetryMarker = "AddPoint";
            inst fn AddPoint_Il2CppString_Il2CppObject_i32_3(name: __il::Gc<__il::Il2CppString>, annotations: __il::Gc<__il::Il2CppObject>, annotationCount: i32) -> crate::GlobalNamespace::OVRTelemetryMarker = "AddPoint";
            inst fn AddPoint_Il2CppString_OVRPlugin_Qpl_Annotation_Builder2(name: __il::Gc<__il::Il2CppString>, annotationBuilder: crate::GlobalNamespace::OVRPlugin_Qpl_Annotation_Builder) -> crate::GlobalNamespace::OVRTelemetryMarker = "AddPoint";
            inst fn AddPoint_OVRTelemetry_MarkerPoint0(point: crate::GlobalNamespace::OVRTelemetry_MarkerPoint) -> crate::GlobalNamespace::OVRTelemetryMarker = "AddPoint";
            inst fn Dispose();
            inst fn GetOVRTelemetryConsent() -> bool;
            inst fn Send() -> crate::GlobalNamespace::OVRTelemetryMarker;
            inst fn SendIf(condition: bool) -> crate::GlobalNamespace::OVRTelemetryMarker;
            inst fn SetResult(result: crate::GlobalNamespace::OVRPlugin_Qpl_ResultType) -> crate::GlobalNamespace::OVRTelemetryMarker;
            inst fn _ctor_OVRTelemetry_TelemetryClient_i32_i64_Il2CppString1(client: __il::Gc<crate::GlobalNamespace::OVRTelemetry_TelemetryClient>, markerId: i32, instanceKey: i32, timestampMs: i64, joinId: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_i32_i64_Il2CppString0(markerId: i32, instanceKey: i32, timestampMs: i64, joindId: __il::Gc<__il::Il2CppString>) = ".ctor";
            static fn get_ApplicationIdentifier() -> __il::Gc<__il::Il2CppString>;
            inst fn get_InstanceKey() -> i32;
            static fn get_IsBatchMode() -> bool;
            inst fn get_MarkerId() -> i32;
            inst fn get_Result() -> crate::GlobalNamespace::OVRPlugin_Qpl_ResultType;
            inst fn get_Sent() -> bool;
            inst fn get_State() -> crate::GlobalNamespace::OVRTelemetryMarker_OVRTelemetryMarkerState;
            static fn get_UnityVersion() -> __il::Gc<__il::Il2CppString>;
            inst fn set_State(value: crate::GlobalNamespace::OVRTelemetryMarker_OVRTelemetryMarkerState);
        }
    }
}
#[cfg(feature = "cordl_class_OVRTelemetryMarker+OVRTelemetryMarkerState")]
cordl_type! {
    #[il2cpp("", "OVRTelemetryMarker/OVRTelemetryMarkerState", feature = "OVRTelemetryMarker+OVRTelemetryMarkerState")]
    struct OVRTelemetryMarker_OVRTelemetryMarkerState {
        fields {
            pub _Sent_k__BackingField: bool,
            pub _Result_k__BackingField: crate::GlobalNamespace::OVRPlugin_Qpl_ResultType,
        }
        methods {
            inst fn _ctor(sent: bool, result: crate::GlobalNamespace::OVRPlugin_Qpl_ResultType) = ".ctor";
            inst fn get_Result() -> crate::GlobalNamespace::OVRPlugin_Qpl_ResultType;
            inst fn get_Sent() -> bool;
            inst fn set_Result(value: crate::GlobalNamespace::OVRPlugin_Qpl_ResultType);
            inst fn set_Sent(value: bool);
        }
    }
}
