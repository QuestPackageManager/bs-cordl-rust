use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_AnalyticsPostResponse")]
cordl_type! {
    #[il2cpp("", "AnalyticsPostResponse", feature = "AnalyticsPostResponse")]
    struct AnalyticsPostResponse {
        fields {
            pub success: bool,
            pub error_message: __il::Gc<__il::Il2CppString>,
        }
    }
}
