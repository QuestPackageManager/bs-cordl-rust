use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Remoting+Activation+IConstructionReturnMessage")]
cordl_type! {
    #[il2cpp("System.Runtime.Remoting.Activation", "IConstructionReturnMessage", feature = "System+Runtime+Remoting+Activation+IConstructionReturnMessage")]
    interface IConstructionReturnMessage, contract = IConstructionReturnMessage_Methods {
        implements {
            crate::System::Runtime::Remoting::Messaging::IMessage,
            crate::System::Runtime::Remoting::Messaging::IMethodMessage,
            crate::System::Runtime::Remoting::Messaging::IMethodReturnMessage,
        }
    }
}
