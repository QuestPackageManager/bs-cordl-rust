use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+PlayerJoinBehavior")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "PlayerJoinBehavior")]
    enum PlayerJoinBehavior: i32 {
        JoinPlayersManually = 2i32,
        JoinPlayersWhenButtonIsPressed = 0i32,
        JoinPlayersWhenJoinActionIsTriggered = 1i32,
    }
}
