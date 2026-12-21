use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Remoting+Messaging+ReturnMessage")]
cordl_type! {
    #[il2cpp("System.Runtime.Remoting.Messaging", "ReturnMessage", feature = "System+Runtime+Remoting+Messaging+ReturnMessage")]
    class ReturnMessage: __il::Il2CppObject {
        implements {
            crate::System::Runtime::Remoting::Messaging::IInternalMessage,
            crate::System::Runtime::Remoting::Messaging::IMessage,
            crate::System::Runtime::Remoting::Messaging::IMethodMessage,
            crate::System::Runtime::Remoting::Messaging::IMethodReturnMessage,
        }
        fields {
            pub _outArgs: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>,
            pub _args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>,
            pub _callCtx: __il::Gc<crate::System::Runtime::Remoting::Messaging::LogicalCallContext>,
            pub _returnValue: __il::Gc<__il::Il2CppObject>,
            pub _uri: __il::Gc<__il::Il2CppString>,
            pub _exception: __il::Gc<crate::System::Exception>,
            pub _methodBase: __il::Gc<crate::System::Reflection::MethodBase>,
            pub _methodName: __il::Gc<__il::Il2CppString>,
            pub _methodSignature: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>,
            pub _typeName: __il::Gc<__il::Il2CppString>,
            pub _properties: __il::Gc<crate::System::Runtime::Remoting::Messaging::MethodReturnDictionary>,
            pub _targetIdentity: __il::Gc<crate::System::Runtime::Remoting::Identity>,
            pub _inArgInfo: __il::Gc<crate::System::Runtime::Remoting::Messaging::ArgInfo>,
        }
        methods {
            inst fn GetArg(argNum: i32) -> __il::Gc<__il::Il2CppObject>;
            ctor fn New_Exception_IMethodCallMessage1(e: __il::Gc<crate::System::Exception>, mcm: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMethodCallMessage>);
            ctor fn New_Il2CppObject_Il2CppArray_i32_LogicalCallContext_IMethodCallMessage0(ret: __il::Gc<__il::Il2CppObject>, outArgs: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>, outArgsCount: i32, callCtx: __il::Gc<crate::System::Runtime::Remoting::Messaging::LogicalCallContext>, mcm: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMethodCallMessage>);
            inst fn System_Runtime_Remoting_Messaging_IInternalMessage_get_TargetIdentity() -> __il::Gc<crate::System::Runtime::Remoting::Identity> = "System.Runtime.Remoting.Messaging.IInternalMessage.get_TargetIdentity";
            inst fn System_Runtime_Remoting_Messaging_IInternalMessage_get_Uri() -> __il::Gc<__il::Il2CppString> = "System.Runtime.Remoting.Messaging.IInternalMessage.get_Uri";
            inst fn System_Runtime_Remoting_Messaging_IInternalMessage_set_TargetIdentity(value: __il::Gc<crate::System::Runtime::Remoting::Identity>) = "System.Runtime.Remoting.Messaging.IInternalMessage.set_TargetIdentity";
            inst fn System_Runtime_Remoting_Messaging_IInternalMessage_set_Uri(value: __il::Gc<__il::Il2CppString>) = "System.Runtime.Remoting.Messaging.IInternalMessage.set_Uri";
            inst fn _ctor_Exception_IMethodCallMessage1(e: __il::Gc<crate::System::Exception>, mcm: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMethodCallMessage>) = ".ctor";
            inst fn _ctor_Il2CppObject_Il2CppArray_i32_LogicalCallContext_IMethodCallMessage0(ret: __il::Gc<__il::Il2CppObject>, outArgs: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>, outArgsCount: i32, callCtx: __il::Gc<crate::System::Runtime::Remoting::Messaging::LogicalCallContext>, mcm: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMethodCallMessage>) = ".ctor";
            inst fn get_ArgCount() -> i32;
            inst fn get_Args() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>;
            inst fn get_Exception() -> __il::Gc<crate::System::Exception>;
            inst fn get_LogicalCallContext() -> __il::Gc<crate::System::Runtime::Remoting::Messaging::LogicalCallContext>;
            inst fn get_MethodBase() -> __il::Gc<crate::System::Reflection::MethodBase>;
            inst fn get_MethodName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_MethodSignature() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_OutArgs() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>;
            virtual(21) fn get_Properties() -> __il::Gc<crate::System::Collections::IDictionary>;
            virtual(22) fn get_ReturnValue() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_TypeName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Uri() -> __il::Gc<__il::Il2CppString>;
            inst fn set_Uri(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
