use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Remoting+Messaging+MethodCall")]
cordl_type! {
    #[il2cpp("System.Runtime.Remoting.Messaging", "MethodCall", feature = "System+Runtime+Remoting+Messaging+MethodCall")]
    class MethodCall: __il::Il2CppObject {
        implements {
            crate::System::Runtime::Remoting::Messaging::IInternalMessage,
            crate::System::Runtime::Remoting::Messaging::IMessage,
            crate::System::Runtime::Remoting::Messaging::IMethodCallMessage,
            crate::System::Runtime::Remoting::Messaging::IMethodMessage,
            crate::System::Runtime::Serialization::ISerializable,
        }
        fields {
            pub _uri: __il::Gc<__il::Il2CppString>,
            pub _typeName: __il::Gc<__il::Il2CppString>,
            pub _methodName: __il::Gc<__il::Il2CppString>,
            pub _args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>,
            pub _methodSignature: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>,
            pub _methodBase: __il::Gc<crate::System::Reflection::MethodBase>,
            pub _callContext: __il::Gc<crate::System::Runtime::Remoting::Messaging::LogicalCallContext>,
            pub _targetIdentity: __il::Gc<crate::System::Runtime::Remoting::Identity>,
            pub _genericArguments: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>,
            pub ExternalProperties: __il::Gc<crate::System::Collections::IDictionary>,
            pub InternalProperties: __il::Gc<crate::System::Collections::IDictionary>,
        }
        methods {
            inst fn CastTo(clientType: __il::Gc<__il::Il2CppString>, serverType: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Type>;
            inst fn CopyFrom(call: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMethodMessage>);
            inst fn GetArg(argNum: i32) -> __il::Gc<__il::Il2CppObject>;
            virtual(20) fn GetObjectData(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            static fn GetTypeNameFromAssemblyQualifiedName(aqname: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            virtual(23) fn Init();
            virtual(22) fn InitDictionary();
            virtual(19) fn InitMethodProperty(key: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppObject>);
            ctor fn New_2();
            ctor fn New_CADMethodCallMessage1(msg: __il::Gc<crate::System::Runtime::Remoting::Messaging::CADMethodCallMessage>);
            ctor fn New_SerializationInfo_StreamingContext0(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            inst fn ResolveMethod();
            inst fn System_Runtime_Remoting_Messaging_IInternalMessage_get_TargetIdentity() -> __il::Gc<crate::System::Runtime::Remoting::Identity> = "System.Runtime.Remoting.Messaging.IInternalMessage.get_TargetIdentity";
            inst fn System_Runtime_Remoting_Messaging_IInternalMessage_get_Uri() -> __il::Gc<__il::Il2CppString> = "System.Runtime.Remoting.Messaging.IInternalMessage.get_Uri";
            inst fn System_Runtime_Remoting_Messaging_IInternalMessage_set_TargetIdentity(value: __il::Gc<crate::System::Runtime::Remoting::Identity>) = "System.Runtime.Remoting.Messaging.IInternalMessage.set_TargetIdentity";
            inst fn System_Runtime_Remoting_Messaging_IInternalMessage_set_Uri(value: __il::Gc<__il::Il2CppString>) = "System.Runtime.Remoting.Messaging.IInternalMessage.set_Uri";
            inst fn _ctor_2() = ".ctor";
            inst fn _ctor_CADMethodCallMessage1(msg: __il::Gc<crate::System::Runtime::Remoting::Messaging::CADMethodCallMessage>) = ".ctor";
            inst fn _ctor_SerializationInfo_StreamingContext0(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = ".ctor";
            inst fn get_ArgCount() -> i32;
            inst fn get_Args() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>;
            inst fn get_GenericArguments() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>;
            inst fn get_LogicalCallContext() -> __il::Gc<crate::System::Runtime::Remoting::Messaging::LogicalCallContext>;
            inst fn get_MethodBase() -> __il::Gc<crate::System::Reflection::MethodBase>;
            inst fn get_MethodName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_MethodSignature() -> __il::Gc<__il::Il2CppObject>;
            virtual(21) fn get_Properties() -> __il::Gc<crate::System::Collections::IDictionary>;
            inst fn get_TypeName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Uri() -> __il::Gc<__il::Il2CppString>;
            inst fn set_Uri(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
