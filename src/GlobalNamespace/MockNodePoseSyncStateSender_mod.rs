use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MockNodePoseSyncStateSender")]
cordl_type! {
    #[il2cpp("", "MockNodePoseSyncStateSender", feature = "MockNodePoseSyncStateSender")]
    class MockNodePoseSyncStateSender: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub _multiplayerSessionManager: __il::Gc<crate::GlobalNamespace::IBeatSaberMultiplayerSessionManager>,
        }
        methods {
            inst fn Dispose();
            inst fn HandleNodePoseSyncStateUpdate(nodePose: __il::Gc<crate::GlobalNamespace::NodePoseSyncStateNetSerializable>, connectedPlayer: __il::Gc<crate::GlobalNamespace::IConnectedPlayer>);
            ctor fn New(multiplayerSessionManager: __il::Gc<crate::GlobalNamespace::IBeatSaberMultiplayerSessionManager>);
            inst fn SendPose(headPose: crate::GlobalNamespace::PoseSerializable, leftHandPose: crate::GlobalNamespace::PoseSerializable, rightHandPose: crate::GlobalNamespace::PoseSerializable);
            inst fn _ctor(multiplayerSessionManager: __il::Gc<crate::GlobalNamespace::IBeatSaberMultiplayerSessionManager>) = ".ctor";
        }
    }
}
