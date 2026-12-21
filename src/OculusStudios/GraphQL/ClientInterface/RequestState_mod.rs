use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OculusStudios+GraphQL+ClientInterface+RequestState")]
cordl_type! {
    #[il2cpp("OculusStudios.GraphQL.ClientInterface", "RequestState")]
    enum RequestState: i32 {
        Complete = 6i32,
        Converting = 4i32,
        Enqueueing = 2i32,
        NotTracked = 0i32,
        Processing = 3i32,
        Retrying = 5i32,
        WaitingToAddToDictionary = 1i32,
        WaitingToRmFromDictionary = 7i32,
    }
}
