use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OSCE+Web+FailedPostRequest")]
cordl_type! {
    #[il2cpp("OSCE.Web", "FailedPostRequest", feature = "OSCE+Web+FailedPostRequest")]
    struct FailedPostRequest {
        fields {
            pub Path: __il::Gc<__il::Il2CppString>,
            pub Json: __il::Gc<__il::Il2CppString>,
            pub ErrorMessage: __il::Gc<__il::Il2CppString>,
            pub AttemptsMade: i32,
            pub Batch: __il::Gc<crate::OSCE::Analytics::LoggerAnalyticsBatch>,
        }
    }
}
