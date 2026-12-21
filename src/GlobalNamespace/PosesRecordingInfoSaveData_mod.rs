use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PosesRecordingInfoSaveData")]
cordl_type! {
    #[il2cpp("", "PosesRecordingInfoSaveData", feature = "PosesRecordingInfoSaveData")]
    class PosesRecordingInfoSaveData: __il::Il2CppObject {
        fields {
            pub _version: __il::Gc<__il::Il2CppString>,
            pub _objectIds: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub _externalCameraCalibration: __il::Gc<crate::GlobalNamespace::PosesRecordingInfoSaveData_ExternalCameraCalibrationSaveData>,
            pub _dataFileName: __il::Gc<__il::Il2CppString>,
        }
        consts {
            kCurrentVersion: &'static str = "1.0.0";
        }
        types {
            #[cfg(feature = "PosesRecordingInfoSaveData+ExternalCameraCalibrationSaveData")]
            pub ExternalCameraCalibrationSaveData = crate::GlobalNamespace::PosesRecordingInfoSaveData_ExternalCameraCalibrationSaveData;
        }
        methods {
            ctor fn New(objectIds: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, externalCameraCalibration: __il::Gc<crate::GlobalNamespace::PosesRecordingInfoSaveData_ExternalCameraCalibrationSaveData>, dataFileName: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(objectIds: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, externalCameraCalibration: __il::Gc<crate::GlobalNamespace::PosesRecordingInfoSaveData_ExternalCameraCalibrationSaveData>, dataFileName: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_dataFileName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_externalCameraCalibration() -> __il::Gc<crate::GlobalNamespace::PosesRecordingInfoSaveData_ExternalCameraCalibrationSaveData>;
            inst fn get_objectIds() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            inst fn get_version() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
#[cfg(feature = "cordl_class_PosesRecordingInfoSaveData+ExternalCameraCalibrationSaveData")]
cordl_type! {
    #[il2cpp("", "PosesRecordingInfoSaveData/ExternalCameraCalibrationSaveData", feature = "PosesRecordingInfoSaveData+ExternalCameraCalibrationSaveData")]
    class PosesRecordingInfoSaveData_ExternalCameraCalibrationSaveData: __il::Il2CppObject {
        fields {
            pub _fieldOfVision: f32,
            pub _nearClip: f32,
            pub _farClip: f32,
            pub _hmdOffset: f32,
            pub _nearOffset: f32,
        }
        methods {
            ctor fn New(fieldOfVision: f32, nearClip: f32, farClip: f32, hmdOffset: f32, nearOffset: f32);
            inst fn _ctor(fieldOfVision: f32, nearClip: f32, farClip: f32, hmdOffset: f32, nearOffset: f32) = ".ctor";
            inst fn get_farClip() -> f32;
            inst fn get_fieldOfVision() -> f32;
            inst fn get_hmdOffset() -> f32;
            inst fn get_nearClip() -> f32;
            inst fn get_nearOffset() -> f32;
        }
    }
}
