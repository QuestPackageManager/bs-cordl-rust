use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_InvitePolicy")]
cordl_type! {
    #[il2cpp("", "InvitePolicy")]
    enum InvitePolicy: i32 {
        AnyoneCanInvite = 1i32,
        NobodyCanInvite = 2i32,
        OnlyConnectionOwnerCanInvite = 0i32,
    }
}
