use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OSCE+Analytics+IdResponse")]
cordl_type! {
    #[il2cpp("OSCE.Analytics", "IdResponse", feature = "OSCE+Analytics+IdResponse")]
    struct IdResponse {
        fields {
            pub rid: __il::Gc<__il::Il2CppString>,
            pub platform_rid: __il::Gc<__il::Il2CppString>,
            pub platform_account_id: __il::Gc<__il::Il2CppString>,
            pub game_specific_id: __il::Gc<__il::Il2CppString>,
        }
    }
}
