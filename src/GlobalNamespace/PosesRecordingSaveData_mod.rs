use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PosesRecordingSaveData")]
cordl_type! {
    #[il2cpp("", "PosesRecordingSaveData", feature = "PosesRecordingSaveData")]
    class PosesRecordingSaveData: __il::Il2CppObject {
        fields {
            pub objectIds: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub keyframes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::PosesRecordingSaveData_TransformsSaveKeyframe>>>,
            pub externalCameraCalibration: __il::Gc<crate::GlobalNamespace::PosesRecordingSaveData_ExternalCameraCalibrationSaveData>,
        }
        types {
            #[cfg(feature = "PosesRecordingSaveData+ExternalCameraCalibrationSaveData")]
            pub ExternalCameraCalibrationSaveData = crate::GlobalNamespace::PosesRecordingSaveData_ExternalCameraCalibrationSaveData;
            #[cfg(feature = "PosesRecordingSaveData+PoseSaveData")]
            pub PoseSaveData = crate::GlobalNamespace::PosesRecordingSaveData_PoseSaveData;
            #[cfg(feature = "PosesRecordingSaveData+TransformsSaveKeyframe")]
            pub TransformsSaveKeyframe = crate::GlobalNamespace::PosesRecordingSaveData_TransformsSaveKeyframe;
        }
        methods {
            ctor fn New(objectIds: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, keyframes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::PosesRecordingSaveData_TransformsSaveKeyframe>>>, externalCameraCalibration: __il::Gc<crate::GlobalNamespace::PosesRecordingSaveData_ExternalCameraCalibrationSaveData>);
            inst fn _ctor(objectIds: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, keyframes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::PosesRecordingSaveData_TransformsSaveKeyframe>>>, externalCameraCalibration: __il::Gc<crate::GlobalNamespace::PosesRecordingSaveData_ExternalCameraCalibrationSaveData>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_PosesRecordingSaveData+ExternalCameraCalibrationSaveData")]
cordl_type! {
    #[il2cpp("", "PosesRecordingSaveData/ExternalCameraCalibrationSaveData", feature = "PosesRecordingSaveData+ExternalCameraCalibrationSaveData")]
    class PosesRecordingSaveData_ExternalCameraCalibrationSaveData: __il::Il2CppObject {
        fields {
            pub fieldOfVision: f32,
            pub nearClip: f32,
            pub farClip: f32,
            pub hmdOffset: f32,
            pub nearOffset: f32,
        }
        methods {
            ctor fn New(fieldOfVision: f32, nearClip: f32, farClip: f32, hmdOffset: f32, nearOffset: f32);
            inst fn _ctor(fieldOfVision: f32, nearClip: f32, farClip: f32, hmdOffset: f32, nearOffset: f32) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_PosesRecordingSaveData+PoseSaveData")]
cordl_type! {
    #[il2cpp("", "PosesRecordingSaveData/PoseSaveData", feature = "PosesRecordingSaveData+PoseSaveData")]
    class PosesRecordingSaveData_PoseSaveData: __il::Il2CppObject {
        fields {
            pub posX: f32,
            pub posY: f32,
            pub posZ: f32,
            pub rotX: f32,
            pub rotY: f32,
            pub rotZ: f32,
            pub rotW: f32,
        }
        methods {
            ctor fn New(posX: f32, posY: f32, posZ: f32, rotX: f32, rotY: f32, rotZ: f32, rotW: f32);
            inst fn _ctor(posX: f32, posY: f32, posZ: f32, rotX: f32, rotY: f32, rotZ: f32, rotW: f32) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_PosesRecordingSaveData+TransformsSaveKeyframe")]
cordl_type! {
    #[il2cpp("", "PosesRecordingSaveData/TransformsSaveKeyframe", feature = "PosesRecordingSaveData+TransformsSaveKeyframe")]
    class PosesRecordingSaveData_TransformsSaveKeyframe: __il::Il2CppObject {
        fields {
            pub poses: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::PosesRecordingSaveData_PoseSaveData>>>,
            pub _cordl_time: f32,
        }
        methods {
            ctor fn New(poses: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::PosesRecordingSaveData_PoseSaveData>>>, _cordl_time: f32);
            inst fn _ctor(poses: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::PosesRecordingSaveData_PoseSaveData>>>, _cordl_time: f32) = ".ctor";
        }
    }
}
