use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Remoting+Messaging+ConstructionCall")]
cordl_type! {
    #[il2cpp("System.Runtime.Remoting.Messaging", "ConstructionCall", feature = "System+Runtime+Remoting+Messaging+ConstructionCall")]
    class ConstructionCall: crate::System::Runtime::Remoting::Messaging::MethodCall {
        implements {
            crate::System::Runtime::Remoting::Activation::IConstructionCallMessage,
            crate::System::Runtime::Remoting::Messaging::IMessage,
            crate::System::Runtime::Remoting::Messaging::IMethodCallMessage,
            crate::System::Runtime::Remoting::Messaging::IMethodMessage,
        }
        fields {
            pub _activator: __il::Gc<crate::System::Runtime::Remoting::Activation::IActivator>,
            pub _activationAttributes: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>,
            pub _contextProperties: __il::Gc<crate::System::Collections::IList>,
            pub _activationType: __il::Gc<crate::System::Type>,
            pub _activationTypeName: __il::Gc<__il::Il2CppString>,
            pub _isContextOk: bool,
            pub _sourceProxy: __il::Gc<crate::System::Runtime::Remoting::Proxies::RemotingProxy>,
        }
        methods {
            virtual(20) fn GetObjectData(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            virtual(22) fn InitDictionary();
            virtual(19) fn InitMethodProperty(key: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppObject>);
            ctor fn New_SerializationInfo_StreamingContext1(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            ctor fn New_Type0(_cordl_type: __il::Gc<crate::System::Type>);
            inst fn SetActivationAttributes(attributes: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>);
            inst fn _ctor_SerializationInfo_StreamingContext1(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = ".ctor";
            inst fn _ctor_Type0(_cordl_type: __il::Gc<crate::System::Type>) = ".ctor";
            inst fn get_ActivationType() -> __il::Gc<crate::System::Type>;
            inst fn get_ActivationTypeName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Activator() -> __il::Gc<crate::System::Runtime::Remoting::Activation::IActivator>;
            inst fn get_CallSiteActivationAttributes() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>;
            inst fn get_ContextProperties() -> __il::Gc<crate::System::Collections::IList>;
            inst fn get_IsContextOk() -> bool;
            virtual(21) fn get_Properties() -> __il::Gc<crate::System::Collections::IDictionary>;
            inst fn get_SourceProxy() -> __il::Gc<crate::System::Runtime::Remoting::Proxies::RemotingProxy>;
            inst fn set_Activator(value: __il::Gc<crate::System::Runtime::Remoting::Activation::IActivator>);
            inst fn set_IsContextOk(value: bool);
            inst fn set_SourceProxy(value: __il::Gc<crate::System::Runtime::Remoting::Proxies::RemotingProxy>);
        }
    }
}
