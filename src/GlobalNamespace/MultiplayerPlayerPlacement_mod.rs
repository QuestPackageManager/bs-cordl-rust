use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplayerPlayerPlacement")]
cordl_type! {
    #[il2cpp("", "MultiplayerPlayerPlacement", feature = "MultiplayerPlayerPlacement")]
    class MultiplayerPlayerPlacement: __il::Il2CppObject {
        methods {
            static fn GetAngleBetweenPlayersWithEvenAdjustment(numberOfPlayers: i32, layout: crate::GlobalNamespace::MultiplayerPlayerLayout) -> f32;
            static fn GetLocalPlayerIndex(otherPlayers: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::GlobalNamespace::IConnectedPlayer>>>, localPlayer: __il::Gc<crate::GlobalNamespace::IConnectedPlayer>) -> i32;
            static fn GetOuterCirclePositionAngleForPlayer(playerIndex: i32, localPlayerIndex: i32, angleBetweenPlayers: f32) -> f32;
            static fn GetOuterCircleRadius(angleBetweenPlayers: f32, innerCircleRadius: f32) -> f32;
            static fn GetPlayerWorldPosition(outerCircleRadius: f32, outerCirclePositionAngle: f32, layout: crate::GlobalNamespace::MultiplayerPlayerLayout) -> crate::UnityEngine::Vector3;
            static fn SortPlayers(players: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::IConnectedPlayer>>>);
        }
    }
}
