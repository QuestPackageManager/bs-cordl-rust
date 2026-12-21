use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MockPlayerLobbyPoseGeneratorAI")]
cordl_type! {
    #[il2cpp("", "MockPlayerLobbyPoseGeneratorAI", feature = "MockPlayerLobbyPoseGeneratorAI")]
    class MockPlayerLobbyPoseGeneratorAI: crate::GlobalNamespace::MockPlayerLobbyPoseGenerator {
        fields {
            pub _random: __il::Gc<crate::System::Random>,
            pub _headPose: crate::UnityEngine::Pose,
            pub _leftHandPose: crate::UnityEngine::Pose,
            pub _rightHandPose: crate::UnityEngine::Pose,
            pub _lastHeadPoseTarget: crate::UnityEngine::Pose,
            pub _lastLeftHandPoseTarget: crate::UnityEngine::Pose,
            pub _lastRightHandPoseTarget: crate::UnityEngine::Pose,
            pub _lastTargetTime: i64,
            pub _headPoseTarget: crate::UnityEngine::Pose,
            pub _leftHandPoseTarget: crate::UnityEngine::Pose,
            pub _rightHandPoseTarget: crate::UnityEngine::Pose,
            pub _nextTargetTime: i64,
        }
        methods {
            virtual(6) fn Init();
            ctor fn New(multiplayerSessionManager: __il::Gc<crate::GlobalNamespace::IBeatSaberMultiplayerSessionManager>);
            virtual(7) fn Tick();
            inst fn _ctor(multiplayerSessionManager: __il::Gc<crate::GlobalNamespace::IBeatSaberMultiplayerSessionManager>) = ".ctor";
        }
    }
}
