use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_NodePoseSyncState")]
cordl_type! {
    #[il2cpp("", "NodePoseSyncState", feature = "NodePoseSyncState")]
    struct NodePoseSyncState {
        implements {
            crate::GlobalNamespace::IEquatableByReference_1<crate::GlobalNamespace::NodePoseSyncState>,
            crate::GlobalNamespace::IStateTable_3<crate::GlobalNamespace::NodePoseSyncState, crate::GlobalNamespace::NodePoseSyncState_NodePose, crate::GlobalNamespace::PoseSerializable>,
            crate::LiteNetLib::Utils::INetSerializable,
        }
        fields {
            pub _head: crate::GlobalNamespace::PoseSerializable,
            pub _leftController: crate::GlobalNamespace::PoseSerializable,
            pub _rightController: crate::GlobalNamespace::PoseSerializable,
        }
        types {
            #[cfg(feature = "NodePoseSyncState+NodePose")]
            pub NodePose = crate::GlobalNamespace::NodePoseSyncState_NodePose;
        }
        methods {
            inst fn ApplyDelta(delta: __il::ByRef<crate::GlobalNamespace::NodePoseSyncState>) -> crate::GlobalNamespace::NodePoseSyncState;
            inst fn Deserialize(reader: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>);
            inst fn Equals(other: __il::ByRef<crate::GlobalNamespace::NodePoseSyncState>) -> bool;
            inst fn GetDelta(latest: __il::ByRef<crate::GlobalNamespace::NodePoseSyncState>) -> crate::GlobalNamespace::NodePoseSyncState;
            inst fn GetSize() -> i32;
            inst fn GetState(nodePose: crate::GlobalNamespace::NodePoseSyncState_NodePose) -> crate::GlobalNamespace::PoseSerializable;
            inst fn IEquatableByReference_NodePoseSyncState__Equals(other: __il::ByRef<crate::GlobalNamespace::NodePoseSyncState>) -> bool = "IEquatableByReference<NodePoseSyncState>.Equals";
            inst fn IStateTable_NodePoseSyncState_NodePoseSyncState_NodePose_PoseSerializable__ApplyDelta(delta: __il::ByRef<crate::GlobalNamespace::NodePoseSyncState>) -> crate::GlobalNamespace::NodePoseSyncState = "IStateTable<NodePoseSyncState,NodePoseSyncState.NodePose,PoseSerializable>.ApplyDelta";
            inst fn IStateTable_NodePoseSyncState_NodePoseSyncState_NodePose_PoseSerializable__GetDelta(stateTable: __il::ByRef<crate::GlobalNamespace::NodePoseSyncState>) -> crate::GlobalNamespace::NodePoseSyncState = "IStateTable<NodePoseSyncState,NodePoseSyncState.NodePose,PoseSerializable>.GetDelta";
            inst fn Serialize(writer: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>);
            inst fn SetState(nodePose: crate::GlobalNamespace::NodePoseSyncState_NodePose, pose: crate::GlobalNamespace::PoseSerializable);
        }
    }
}
#[cfg(feature = "cordl_class_NodePoseSyncState+NodePose")]
cordl_type! {
    #[il2cpp("", "NodePoseSyncState/NodePose")]
    enum NodePoseSyncState_NodePose: i32 {
        Count = 3i32,
        Head = 0i32,
        LeftController = 1i32,
        RightController = 2i32,
    }
}
