use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapEditorStartTestLevelData")]
cordl_type! {
    #[il2cpp("", "BeatmapEditorStartTestLevelData", feature = "BeatmapEditorStartTestLevelData")]
    struct BeatmapEditorStartTestLevelData {
        fields {
            pub fpfc: crate::GlobalNamespace::BeatmapEditorStartTestLevelData_FpfcData,
            pub overdrawData: crate::GlobalNamespace::BeatmapEditorStartTestLevelData_OverdrawData,
            pub recordingData: crate::GlobalNamespace::BeatmapEditorStartTestLevelData_RecordingData,
        }
        types {
            #[cfg(feature = "BeatmapEditorStartTestLevelData+FpfcData")]
            pub FpfcData = crate::GlobalNamespace::BeatmapEditorStartTestLevelData_FpfcData;
            #[cfg(feature = "BeatmapEditorStartTestLevelData+OverdrawData")]
            pub OverdrawData = crate::GlobalNamespace::BeatmapEditorStartTestLevelData_OverdrawData;
            #[cfg(feature = "BeatmapEditorStartTestLevelData+RecordingData")]
            pub RecordingData = crate::GlobalNamespace::BeatmapEditorStartTestLevelData_RecordingData;
        }
    }
}
#[cfg(feature = "cordl_class_BeatmapEditorStartTestLevelData+FpfcData")]
cordl_type! {
    #[il2cpp("", "BeatmapEditorStartTestLevelData/FpfcData", feature = "BeatmapEditorStartTestLevelData+FpfcData")]
    struct BeatmapEditorStartTestLevelData_FpfcData {
        fields {
            pub enabled: bool,
            pub cameraFov: i32,
        }
    }
}
#[cfg(feature = "cordl_class_BeatmapEditorStartTestLevelData+OverdrawData")]
cordl_type! {
    #[il2cpp("", "BeatmapEditorStartTestLevelData/OverdrawData", feature = "BeatmapEditorStartTestLevelData+OverdrawData")]
    struct BeatmapEditorStartTestLevelData_OverdrawData {
        fields {
            pub enabled: bool,
            pub computeBuffer: __il::Gc<crate::UnityEngine::ComputeBuffer>,
            pub audioClipFrequency: i32,
            pub samplesPerOverdrawBucket: f32,
        }
    }
}
#[cfg(feature = "cordl_class_BeatmapEditorStartTestLevelData+RecordingData")]
cordl_type! {
    #[il2cpp("", "BeatmapEditorStartTestLevelData/RecordingData", feature = "BeatmapEditorStartTestLevelData+RecordingData")]
    struct BeatmapEditorStartTestLevelData_RecordingData {
        fields {
            pub recorderMode: crate::GlobalNamespace::VRControllersRecorder_Mode,
            pub positionOffset: crate::UnityEngine::Vector3,
            pub rotationOffset: crate::UnityEngine::Vector3,
            pub headSmoothing: f32,
            pub controllersSmoothing: f32,
            pub controllersTimeOffset: f32,
            pub cameraFov: f32,
            pub recordingPath: __il::Gc<__il::Il2CppString>,
        }
        methods {
            inst fn CreatePlaybackSettings() -> __il::Gc<crate::GlobalNamespace::RecordingPlaybackSettings>;
            inst fn get_playmodeOptions() -> crate::GlobalNamespace::PlaymodeOptions;
        }
    }
}
