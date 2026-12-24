use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Remoting+Messaging+IMessage")]
cordl_type! {
    #[il2cpp("System.Runtime.Remoting.Messaging", "IMessage", feature = "System+Runtime+Remoting+Messaging+IMessage")]
    interface IMessage, contract = IMessage_Methods {
        methods {
            virtual(0) fn get_Properties() -> __il::Gc<crate::System::Collections::IDictionary>;
        }
    }
}
