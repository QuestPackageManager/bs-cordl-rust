use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_RecPlayBehaviour")]
cordl_type! {
    #[il2cpp("", "RecPlayBehaviour", feature = "RecPlayBehaviour")]
    class RecPlayBehaviour: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _beatmapCallbacksController: __il::Gc<crate::GlobalNamespace::BeatmapCallbacksController>,
            pub _playerTransforms: __il::Gc<crate::GlobalNamespace::PlayerTransforms>,
            pub _playerControllers: __il::Gc<crate::GlobalNamespace::PlayerVRControllersManager>,
            pub _vrCenterAdjust: __il::Gc<crate::GlobalNamespace::VRCenterAdjust>,
            pub _hmdCamera: __il::Gc<crate::UnityEngine::Camera>,
            pub _state: __il::Gc<crate::BeatSaber::Automation::RecPlayBehaviourState>,
            pub _capturer: __il::Gc<crate::BeatSaber::RecPlay::PlayerPoseCapturer>,
            pub _sampler: __il::Gc<crate::BeatSaber::RecPlay::PlayerPoseSampler>,
            pub _headNoise: crate::BeatSaber::RecPlay::PoseNoise,
            pub _recodingFilePath: __il::Gc<__il::Il2CppString>,
            pub _recording: bool,
            pub _playback: bool,
        }
        methods {
            inst fn CleanUp();
            inst fn Configure();
            static fn CreateAutoLevelRecording(sceneSetup: __il::Gc<crate::GlobalNamespace::GameplayCoreSceneSetupData>, beatmapSpawnerController: __il::Gc<crate::GlobalNamespace::BeatmapObjectSpawnController>) -> crate::BeatSaber::RecPlay::PlayerPoseFrames;
            static fn CreateRecordingPath(key: crate::GlobalNamespace::BeatmapKey) -> __il::Gc<__il::Il2CppString>;
            inst fn Init(sceneSetup: __il::Gc<crate::GlobalNamespace::GameplayCoreSceneSetupData>, beatmapSpawnerController: __il::Gc<crate::GlobalNamespace::BeatmapObjectSpawnController>);
            inst fn LateUpdate();
            static fn LoadLevelRecording(path: __il::Gc<__il::Il2CppString>) -> crate::BeatSaber::RecPlay::PlayerPoseFrames;
            ctor fn New();
            inst fn OnDestroy();
            inst fn OnDisable();
            inst fn Play();
            inst fn Record();
            static fn SavePlayerPoseFrames(path: __il::Gc<__il::Il2CppString>, frames: __il::ByRef<crate::BeatSaber::RecPlay::PlayerPoseFrames>);
            inst fn SaveRecording();
            inst fn Update();
            static fn _Play_g__ExtractLocalPose_13_0(transform: __il::Gc<crate::UnityEngine::Transform>) -> crate::UnityEngine::Pose = "<Play>g__ExtractLocalPose|13_0";
            static fn _Record_g__ExtractGlobalPose_14_0(transform: __il::Gc<crate::UnityEngine::Transform>) -> crate::UnityEngine::Pose = "<Record>g__ExtractGlobalPose|14_0";
            inst fn _ctor() = ".ctor";
        }
    }
}
