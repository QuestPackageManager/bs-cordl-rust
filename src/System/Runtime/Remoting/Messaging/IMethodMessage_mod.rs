use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Remoting+Messaging+IMethodMessage")]
cordl_type! {
    #[il2cpp("System.Runtime.Remoting.Messaging", "IMethodMessage", feature = "System+Runtime+Remoting+Messaging+IMethodMessage")]
    interface IMethodMessage, contract = IMethodMessage_Methods {
        implements {
            crate::System::Runtime::Remoting::Messaging::IMessage,
        }
        methods {
            virtual(8) fn GetArg(argNum: i32) -> __il::Gc<__il::Il2CppObject>;
            virtual(0) fn get_ArgCount() -> i32;
            virtual(1) fn get_Args() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>;
            virtual(2) fn get_LogicalCallContext() -> __il::Gc<crate::System::Runtime::Remoting::Messaging::LogicalCallContext>;
            virtual(3) fn get_MethodBase() -> __il::Gc<crate::System::Reflection::MethodBase>;
            virtual(4) fn get_MethodName() -> __il::Gc<__il::Il2CppString>;
            virtual(5) fn get_MethodSignature() -> __il::Gc<__il::Il2CppObject>;
            virtual(6) fn get_TypeName() -> __il::Gc<__il::Il2CppString>;
            virtual(7) fn get_Uri() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
