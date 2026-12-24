use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Remoting+Channels+ISecurableChannel")]
cordl_type! {
    #[il2cpp("System.Runtime.Remoting.Channels", "ISecurableChannel", feature = "System+Runtime+Remoting+Channels+ISecurableChannel")]
    interface ISecurableChannel, contract = ISecurableChannel_Methods {
        methods {
            virtual(0) fn set_IsSecured(value: bool);
        }
    }
}
