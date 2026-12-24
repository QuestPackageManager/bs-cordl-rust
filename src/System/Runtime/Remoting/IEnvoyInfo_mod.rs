use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Remoting+IEnvoyInfo")]
cordl_type! {
    #[il2cpp("System.Runtime.Remoting", "IEnvoyInfo", feature = "System+Runtime+Remoting+IEnvoyInfo")]
    interface IEnvoyInfo, contract = IEnvoyInfo_Methods {
        methods {
            virtual(0) fn get_EnvoySinks() -> __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessageSink>;
        }
    }
}
