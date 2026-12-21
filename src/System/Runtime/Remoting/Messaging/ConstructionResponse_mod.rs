use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Remoting+Messaging+ConstructionResponse")]
cordl_type! {
    #[il2cpp("System.Runtime.Remoting.Messaging", "ConstructionResponse", feature = "System+Runtime+Remoting+Messaging+ConstructionResponse")]
    class ConstructionResponse: crate::System::Runtime::Remoting::Messaging::MethodResponse {
        implements {
            crate::System::Runtime::Remoting::Activation::IConstructionReturnMessage,
            crate::System::Runtime::Remoting::Messaging::IMessage,
            crate::System::Runtime::Remoting::Messaging::IMethodMessage,
            crate::System::Runtime::Remoting::Messaging::IMethodReturnMessage,
        }
        methods {
            ctor fn New_Exception_IMethodCallMessage1(e: __il::Gc<crate::System::Exception>, msg: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMethodCallMessage>);
            ctor fn New_Il2CppObject_LogicalCallContext_IMethodCallMessage0(resultObject: __il::Gc<__il::Il2CppObject>, callCtx: __il::Gc<crate::System::Runtime::Remoting::Messaging::LogicalCallContext>, msg: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMethodCallMessage>);
            ctor fn New_SerializationInfo_StreamingContext2(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            inst fn _ctor_Exception_IMethodCallMessage1(e: __il::Gc<crate::System::Exception>, msg: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMethodCallMessage>) = ".ctor";
            inst fn _ctor_Il2CppObject_LogicalCallContext_IMethodCallMessage0(resultObject: __il::Gc<__il::Il2CppObject>, callCtx: __il::Gc<crate::System::Runtime::Remoting::Messaging::LogicalCallContext>, msg: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMethodCallMessage>) = ".ctor";
            inst fn _ctor_SerializationInfo_StreamingContext2(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = ".ctor";
            virtual(22) fn get_Properties() -> __il::Gc<crate::System::Collections::IDictionary>;
        }
    }
}
