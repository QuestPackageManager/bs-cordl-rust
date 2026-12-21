use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+PlayerNotifications")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "PlayerNotifications")]
    enum PlayerNotifications: i32 {
        BroadcastMessages = 1i32,
        InvokeCSharpEvents = 3i32,
        InvokeUnityEvents = 2i32,
        SendMessages = 0i32,
    }
}
