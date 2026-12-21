use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PosesRecordingData")]
cordl_type! {
    #[il2cpp("", "PosesRecordingData", feature = "PosesRecordingData")]
    class PosesRecordingData: __il::Il2CppObject {
        fields {
            pub objectIds: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub keyframes: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::PosesRecordingData_TransformsKeyframe>>>,
            pub externalCameraCalibration: __il::Gc<crate::GlobalNamespace::PosesRecordingData_ExternalCameraCalibration>,
        }
        types {
            #[cfg(feature = "PosesRecordingData+ExternalCameraCalibration")]
            pub ExternalCameraCalibration = crate::GlobalNamespace::PosesRecordingData_ExternalCameraCalibration;
            #[cfg(feature = "PosesRecordingData+TransformsKeyframe")]
            pub TransformsKeyframe = crate::GlobalNamespace::PosesRecordingData_TransformsKeyframe;
        }
        methods {
            inst fn AddKeyframe(keyframe: __il::Gc<crate::GlobalNamespace::PosesRecordingData_TransformsKeyframe>);
            inst fn Contains(objectId: __il::Gc<__il::Il2CppString>) -> bool;
            ctor fn New_List_1_PosesRecordingData_ExternalCameraCalibration1(objectIds: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, keyframes: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::PosesRecordingData_TransformsKeyframe>>>, externalCameraCalibration: __il::Gc<crate::GlobalNamespace::PosesRecordingData_ExternalCameraCalibration>);
            ctor fn New_PosesRecordingData_ExternalCameraCalibration0(objectIds: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, externalCameraCalibration: __il::Gc<crate::GlobalNamespace::PosesRecordingData_ExternalCameraCalibration>);
            inst fn ObjectIndex(objectId: __il::Gc<__il::Il2CppString>) -> i32;
            inst fn _ctor_List_1_PosesRecordingData_ExternalCameraCalibration1(objectIds: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, keyframes: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::PosesRecordingData_TransformsKeyframe>>>, externalCameraCalibration: __il::Gc<crate::GlobalNamespace::PosesRecordingData_ExternalCameraCalibration>) = ".ctor";
            inst fn _ctor_PosesRecordingData_ExternalCameraCalibration0(objectIds: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, externalCameraCalibration: __il::Gc<crate::GlobalNamespace::PosesRecordingData_ExternalCameraCalibration>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_PosesRecordingData+ExternalCameraCalibration")]
cordl_type! {
    #[il2cpp("", "PosesRecordingData/ExternalCameraCalibration", feature = "PosesRecordingData+ExternalCameraCalibration")]
    class PosesRecordingData_ExternalCameraCalibration: __il::Il2CppObject {
        fields {
            pub fieldOfVision: f32,
            pub nearClip: f32,
            pub farClip: f32,
            pub hmdOffset: f32,
            pub nearOffset: f32,
        }
        methods {
            ctor fn New_Camera1(camera: __il::Gc<crate::UnityEngine::Camera>);
            ctor fn New_f32_f32_f32_f32_f32_0(fieldOfVision: f32, nearClip: f32, farClip: f32, hmdOffset: f32, nearOffset: f32);
            inst fn _ctor_Camera1(camera: __il::Gc<crate::UnityEngine::Camera>) = ".ctor";
            inst fn _ctor_f32_f32_f32_f32_f32_0(fieldOfVision: f32, nearClip: f32, farClip: f32, hmdOffset: f32, nearOffset: f32) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_PosesRecordingData+TransformsKeyframe")]
cordl_type! {
    #[il2cpp("", "PosesRecordingData/TransformsKeyframe", feature = "PosesRecordingData+TransformsKeyframe")]
    class PosesRecordingData_TransformsKeyframe: __il::Il2CppObject {
        fields {
            pub poses: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Pose>>,
            pub _cordl_time: f32,
        }
        methods {
            ctor fn New(poses: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Pose>>, _cordl_time: f32);
            inst fn _ctor(poses: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Pose>>, _cordl_time: f32) = ".ctor";
        }
    }
}
