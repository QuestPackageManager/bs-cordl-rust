use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Remoting+Messaging+IInternalMessage")]
cordl_type! {
    #[il2cpp("System.Runtime.Remoting.Messaging", "IInternalMessage", feature = "System+Runtime+Remoting+Messaging+IInternalMessage")]
    interface IInternalMessage, contract = IInternalMessage_Methods {
        methods {
            virtual(0) fn get_TargetIdentity() -> __il::Gc<crate::System::Runtime::Remoting::Identity>;
            virtual(2) fn get_Uri() -> __il::Gc<__il::Il2CppString>;
            virtual(1) fn set_TargetIdentity(value: __il::Gc<crate::System::Runtime::Remoting::Identity>);
            virtual(3) fn set_Uri(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
