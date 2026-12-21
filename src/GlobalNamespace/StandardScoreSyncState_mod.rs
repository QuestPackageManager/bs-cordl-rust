use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_StandardScoreSyncState")]
cordl_type! {
    #[il2cpp("", "StandardScoreSyncState", feature = "StandardScoreSyncState")]
    struct StandardScoreSyncState {
        implements {
            crate::GlobalNamespace::IEquatableByReference_1<crate::GlobalNamespace::StandardScoreSyncState>,
            crate::GlobalNamespace::IStateTable_3<crate::GlobalNamespace::StandardScoreSyncState, crate::GlobalNamespace::StandardScoreSyncState_Score, i32>,
            crate::LiteNetLib::Utils::INetSerializable,
        }
        fields {
            pub _modifiedScore: i32,
            pub _multipliedScore: i32,
            pub _immediateMaxPossibleMultipliedScore: i32,
            pub _combo: i32,
            pub _multiplier: i32,
        }
        types {
            #[cfg(feature = "StandardScoreSyncState+Score")]
            pub Score = crate::GlobalNamespace::StandardScoreSyncState_Score;
        }
        methods {
            inst fn ApplyDelta(delta: __il::ByRef<crate::GlobalNamespace::StandardScoreSyncState>) -> crate::GlobalNamespace::StandardScoreSyncState;
            inst fn Deserialize(reader: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>);
            inst fn Equals(other: __il::ByRef<crate::GlobalNamespace::StandardScoreSyncState>) -> bool;
            inst fn GetDelta(stateTable: __il::ByRef<crate::GlobalNamespace::StandardScoreSyncState>) -> crate::GlobalNamespace::StandardScoreSyncState;
            inst fn GetSize() -> i32;
            inst fn GetState(s: crate::GlobalNamespace::StandardScoreSyncState_Score) -> i32;
            inst fn IEquatableByReference_StandardScoreSyncState__Equals(other: __il::ByRef<crate::GlobalNamespace::StandardScoreSyncState>) -> bool = "IEquatableByReference<StandardScoreSyncState>.Equals";
            inst fn IStateTable_StandardScoreSyncState_StandardScoreSyncState_Score_System_Int32__ApplyDelta(delta: __il::ByRef<crate::GlobalNamespace::StandardScoreSyncState>) -> crate::GlobalNamespace::StandardScoreSyncState = "IStateTable<StandardScoreSyncState,StandardScoreSyncState.Score,System.Int32>.ApplyDelta";
            inst fn IStateTable_StandardScoreSyncState_StandardScoreSyncState_Score_System_Int32__GetDelta(stateTable: __il::ByRef<crate::GlobalNamespace::StandardScoreSyncState>) -> crate::GlobalNamespace::StandardScoreSyncState = "IStateTable<StandardScoreSyncState,StandardScoreSyncState.Score,System.Int32>.GetDelta";
            inst fn Serialize(writer: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>);
            inst fn SetState(s: crate::GlobalNamespace::StandardScoreSyncState_Score, value: i32);
        }
    }
}
#[cfg(feature = "cordl_class_StandardScoreSyncState+Score")]
cordl_type! {
    #[il2cpp("", "StandardScoreSyncState/Score")]
    enum StandardScoreSyncState_Score: i32 {
        Combo = 3i32,
        Count = 5i32,
        ImmediateMaxPossibleMultipliedScore = 2i32,
        ModifiedScore = 0i32,
        MultipliedScore = 1i32,
        Multiplier = 4i32,
    }
}
