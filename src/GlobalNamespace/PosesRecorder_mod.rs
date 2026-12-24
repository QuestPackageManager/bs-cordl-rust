use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PosesRecorder")]
cordl_type! {
    #[il2cpp("", "PosesRecorder", feature = "PosesRecorder")]
    class PosesRecorder: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _audioTimeSyncController: __il::Gc<crate::GlobalNamespace::AudioTimeSyncController>,
            pub _transforms: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Transform>>>,
            pub _data: __il::Gc<crate::GlobalNamespace::PosesRecordingData>,
        }
        methods {
            inst fn Init(poseObjects: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::PoseObject>>>, externalCameraCalibration: __il::Gc<crate::GlobalNamespace::PosesRecordingData_ExternalCameraCalibration>);
            inst fn LateUpdate();
            ctor fn New();
            inst fn RecordTick(_cordl_time: f32);
            inst fn StartRecording();
            inst fn StopRecording();
            inst fn _ctor() = ".ctor";
            inst fn get_data() -> __il::Gc<crate::GlobalNamespace::PosesRecordingData>;
        }
    }
}
