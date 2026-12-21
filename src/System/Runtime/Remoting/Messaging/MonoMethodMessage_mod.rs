use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Remoting+Messaging+MonoMethodMessage")]
cordl_type! {
    #[il2cpp("System.Runtime.Remoting.Messaging", "MonoMethodMessage", feature = "System+Runtime+Remoting+Messaging+MonoMethodMessage")]
    class MonoMethodMessage: __il::Il2CppObject {
        implements {
            crate::System::Runtime::Remoting::Messaging::IInternalMessage,
            crate::System::Runtime::Remoting::Messaging::IMessage,
            crate::System::Runtime::Remoting::Messaging::IMethodCallMessage,
            crate::System::Runtime::Remoting::Messaging::IMethodMessage,
            crate::System::Runtime::Remoting::Messaging::IMethodReturnMessage,
        }
        fields {
            pub method: __il::Gc<crate::System::Reflection::RuntimeMethodInfo>,
            pub args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>,
            pub names: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub arg_types: __il::Gc<__il::Il2CppArray<u8>>,
            pub ctx: __il::Gc<crate::System::Runtime::Remoting::Messaging::LogicalCallContext>,
            pub rval: __il::Gc<__il::Il2CppObject>,
            pub exc: __il::Gc<crate::System::Exception>,
            pub asyncResult: __il::Gc<crate::System::Runtime::Remoting::Messaging::AsyncResult>,
            pub call_type: crate::System::Runtime::Remoting::Messaging::CallType,
            pub uri: __il::Gc<__il::Il2CppString>,
            pub properties: __il::Gc<crate::System::Runtime::Remoting::Messaging::MCMDictionary>,
            pub identity: __il::Gc<crate::System::Runtime::Remoting::Identity>,
            pub methodSignature: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>,
        }
        methods {
            inst fn GetArg(arg_num: i32) -> __il::Gc<__il::Il2CppObject>;
            static fn GetMethodInfo(_cordl_type: __il::Gc<crate::System::Type>, methodName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Reflection::MethodInfo>;
            inst fn InitMessage(method: __il::Gc<crate::System::Reflection::RuntimeMethodInfo>, out_args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>);
            inst fn NeedsOutProcessing(outCount: __il::ByRefMut<i32>) -> bool;
            ctor fn New_MethodBase_Il2CppArray0(method: __il::Gc<crate::System::Reflection::MethodBase>, out_args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>);
            ctor fn New_MethodInfo_Il2CppArray_Il2CppArray1(minfo: __il::Gc<crate::System::Reflection::MethodInfo>, in_args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>, out_args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>);
            ctor fn New_Type_Il2CppString_Il2CppArray2(_cordl_type: __il::Gc<crate::System::Type>, methodName: __il::Gc<__il::Il2CppString>, in_args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>);
            inst fn System_Runtime_Remoting_Messaging_IInternalMessage_get_TargetIdentity() -> __il::Gc<crate::System::Runtime::Remoting::Identity> = "System.Runtime.Remoting.Messaging.IInternalMessage.get_TargetIdentity";
            inst fn System_Runtime_Remoting_Messaging_IInternalMessage_set_TargetIdentity(value: __il::Gc<crate::System::Runtime::Remoting::Identity>) = "System.Runtime.Remoting.Messaging.IInternalMessage.set_TargetIdentity";
            inst fn _ctor_MethodBase_Il2CppArray0(method: __il::Gc<crate::System::Reflection::MethodBase>, out_args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) = ".ctor";
            inst fn _ctor_MethodInfo_Il2CppArray_Il2CppArray1(minfo: __il::Gc<crate::System::Reflection::MethodInfo>, in_args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>, out_args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) = ".ctor";
            inst fn _ctor_Type_Il2CppString_Il2CppArray2(_cordl_type: __il::Gc<crate::System::Type>, methodName: __il::Gc<__il::Il2CppString>, in_args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) = ".ctor";
            inst fn get_ArgCount() -> i32;
            inst fn get_Args() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>;
            inst fn get_AsyncResult() -> __il::Gc<crate::System::Runtime::Remoting::Messaging::AsyncResult>;
            inst fn get_CallType() -> crate::System::Runtime::Remoting::Messaging::CallType;
            inst fn get_Exception() -> __il::Gc<crate::System::Exception>;
            inst fn get_LogicalCallContext() -> __il::Gc<crate::System::Runtime::Remoting::Messaging::LogicalCallContext>;
            inst fn get_MethodBase() -> __il::Gc<crate::System::Reflection::MethodBase>;
            inst fn get_MethodName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_MethodSignature() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_OutArgCount() -> i32;
            inst fn get_OutArgs() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>;
            inst fn get_Properties() -> __il::Gc<crate::System::Collections::IDictionary>;
            inst fn get_ReturnValue() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_TypeName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Uri() -> __il::Gc<__il::Il2CppString>;
            inst fn set_LogicalCallContext(value: __il::Gc<crate::System::Runtime::Remoting::Messaging::LogicalCallContext>);
            inst fn set_Uri(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
