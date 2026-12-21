use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OculusStudios+GraphQL+ClientInterface+FailureHandlingMethod")]
cordl_type! {
    #[il2cpp("OculusStudios.GraphQL.ClientInterface", "FailureHandlingMethod")]
    enum FailureHandlingMethod: i32 {
        GoOffline = 0i32,
        Retry = 1i32,
        Silent = 2i32,
    }
}
