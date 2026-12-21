use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Remoting+Messaging+MethodResponse")]
cordl_type! {
    #[il2cpp("System.Runtime.Remoting.Messaging", "MethodResponse", feature = "System+Runtime+Remoting+Messaging+MethodResponse")]
    class MethodResponse: __il::Il2CppObject {
        implements {
            crate::System::Runtime::Remoting::Messaging::IInternalMessage,
            crate::System::Runtime::Remoting::Messaging::IMessage,
            crate::System::Runtime::Remoting::Messaging::IMethodMessage,
            crate::System::Runtime::Remoting::Messaging::IMethodReturnMessage,
            crate::System::Runtime::Serialization::ISerializable,
        }
        fields {
            pub _methodName: __il::Gc<__il::Il2CppString>,
            pub _uri: __il::Gc<__il::Il2CppString>,
            pub _typeName: __il::Gc<__il::Il2CppString>,
            pub _methodBase: __il::Gc<crate::System::Reflection::MethodBase>,
            pub _returnValue: __il::Gc<__il::Il2CppObject>,
            pub _exception: __il::Gc<crate::System::Exception>,
            pub _methodSignature: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>,
            pub _inArgInfo: __il::Gc<crate::System::Runtime::Remoting::Messaging::ArgInfo>,
            pub _args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>,
            pub _outArgs: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>,
            pub _callMsg: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMethodCallMessage>,
            pub _callContext: __il::Gc<crate::System::Runtime::Remoting::Messaging::LogicalCallContext>,
            pub _targetIdentity: __il::Gc<crate::System::Runtime::Remoting::Identity>,
            pub ExternalProperties: __il::Gc<crate::System::Collections::IDictionary>,
            pub InternalProperties: __il::Gc<crate::System::Collections::IDictionary>,
        }
        methods {
            inst fn GetArg(argNum: i32) -> __il::Gc<__il::Il2CppObject>;
            virtual(23) fn GetObjectData(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            inst fn InitMethodProperty(key: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppObject>);
            ctor fn New_Exception_IMethodCallMessage0(e: __il::Gc<crate::System::Exception>, msg: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMethodCallMessage>);
            ctor fn New_IMethodCallMessage_CADMethodReturnMessage2(msg: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMethodCallMessage>, retmsg: __il::Gc<crate::System::Runtime::Remoting::Messaging::CADMethodReturnMessage>);
            ctor fn New_Il2CppObject_Il2CppArray_LogicalCallContext_IMethodCallMessage1(returnValue: __il::Gc<__il::Il2CppObject>, outArgs: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>, callCtx: __il::Gc<crate::System::Runtime::Remoting::Messaging::LogicalCallContext>, msg: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMethodCallMessage>);
            ctor fn New_SerializationInfo_StreamingContext3(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            inst fn System_Runtime_Remoting_Messaging_IInternalMessage_get_TargetIdentity() -> __il::Gc<crate::System::Runtime::Remoting::Identity> = "System.Runtime.Remoting.Messaging.IInternalMessage.get_TargetIdentity";
            inst fn System_Runtime_Remoting_Messaging_IInternalMessage_get_Uri() -> __il::Gc<__il::Il2CppString> = "System.Runtime.Remoting.Messaging.IInternalMessage.get_Uri";
            inst fn System_Runtime_Remoting_Messaging_IInternalMessage_set_TargetIdentity(value: __il::Gc<crate::System::Runtime::Remoting::Identity>) = "System.Runtime.Remoting.Messaging.IInternalMessage.set_TargetIdentity";
            inst fn System_Runtime_Remoting_Messaging_IInternalMessage_set_Uri(value: __il::Gc<__il::Il2CppString>) = "System.Runtime.Remoting.Messaging.IInternalMessage.set_Uri";
            inst fn _ctor_Exception_IMethodCallMessage0(e: __il::Gc<crate::System::Exception>, msg: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMethodCallMessage>) = ".ctor";
            inst fn _ctor_IMethodCallMessage_CADMethodReturnMessage2(msg: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMethodCallMessage>, retmsg: __il::Gc<crate::System::Runtime::Remoting::Messaging::CADMethodReturnMessage>) = ".ctor";
            inst fn _ctor_Il2CppObject_Il2CppArray_LogicalCallContext_IMethodCallMessage1(returnValue: __il::Gc<__il::Il2CppObject>, outArgs: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>, callCtx: __il::Gc<crate::System::Runtime::Remoting::Messaging::LogicalCallContext>, msg: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMethodCallMessage>) = ".ctor";
            inst fn _ctor_SerializationInfo_StreamingContext3(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = ".ctor";
            inst fn get_ArgCount() -> i32;
            inst fn get_Args() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>;
            inst fn get_Exception() -> __il::Gc<crate::System::Exception>;
            inst fn get_LogicalCallContext() -> __il::Gc<crate::System::Runtime::Remoting::Messaging::LogicalCallContext>;
            inst fn get_MethodBase() -> __il::Gc<crate::System::Reflection::MethodBase>;
            inst fn get_MethodName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_MethodSignature() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_OutArgs() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>;
            virtual(22) fn get_Properties() -> __il::Gc<crate::System::Collections::IDictionary>;
            inst fn get_ReturnValue() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_TypeName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Uri() -> __il::Gc<__il::Il2CppString>;
            inst fn set_Uri(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
