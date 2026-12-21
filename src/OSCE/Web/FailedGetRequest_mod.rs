use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OSCE+Web+FailedGetRequest")]
cordl_type! {
    #[il2cpp("OSCE.Web", "FailedGetRequest", feature = "OSCE+Web+FailedGetRequest")]
    struct FailedGetRequest {
        fields {
            pub Path: __il::Gc<__il::Il2CppString>,
            pub Query: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppString>>>,
            pub AttemptsMade: i32,
        }
    }
}
