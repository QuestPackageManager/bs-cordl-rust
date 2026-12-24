use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Remoting+Messaging+IMethodCallMessage")]
cordl_type! {
    #[il2cpp("System.Runtime.Remoting.Messaging", "IMethodCallMessage", feature = "System+Runtime+Remoting+Messaging+IMethodCallMessage")]
    interface IMethodCallMessage, contract = IMethodCallMessage_Methods {
        implements {
            crate::System::Runtime::Remoting::Messaging::IMessage,
            crate::System::Runtime::Remoting::Messaging::IMethodMessage,
        }
    }
}
