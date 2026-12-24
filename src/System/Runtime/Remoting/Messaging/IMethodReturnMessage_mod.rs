use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Remoting+Messaging+IMethodReturnMessage")]
cordl_type! {
    #[il2cpp("System.Runtime.Remoting.Messaging", "IMethodReturnMessage", feature = "System+Runtime+Remoting+Messaging+IMethodReturnMessage")]
    interface IMethodReturnMessage, contract = IMethodReturnMessage_Methods {
        implements {
            crate::System::Runtime::Remoting::Messaging::IMessage,
            crate::System::Runtime::Remoting::Messaging::IMethodMessage,
        }
        methods {
            virtual(0) fn get_Exception() -> __il::Gc<crate::System::Exception>;
            virtual(1) fn get_OutArgs() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>;
            virtual(2) fn get_ReturnValue() -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
