use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Remoting+Messaging+ErrorMessage")]
cordl_type! {
    #[il2cpp("System.Runtime.Remoting.Messaging", "ErrorMessage", feature = "System+Runtime+Remoting+Messaging+ErrorMessage")]
    class ErrorMessage: __il::Il2CppObject {
        implements {
            crate::System::Runtime::Remoting::Messaging::IMessage,
            crate::System::Runtime::Remoting::Messaging::IMethodCallMessage,
            crate::System::Runtime::Remoting::Messaging::IMethodMessage,
        }
        fields {
            pub _uri: __il::Gc<__il::Il2CppString>,
        }
        methods {
            inst fn GetArg(arg_num: i32) -> __il::Gc<__il::Il2CppObject>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_ArgCount() -> i32;
            inst fn get_Args() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>;
            inst fn get_LogicalCallContext() -> __il::Gc<crate::System::Runtime::Remoting::Messaging::LogicalCallContext>;
            inst fn get_MethodBase() -> __il::Gc<crate::System::Reflection::MethodBase>;
            inst fn get_MethodName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_MethodSignature() -> __il::Gc<__il::Il2CppObject>;
            virtual(14) fn get_Properties() -> __il::Gc<crate::System::Collections::IDictionary>;
            inst fn get_TypeName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Uri() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
