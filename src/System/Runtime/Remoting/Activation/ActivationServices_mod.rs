use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Remoting+Activation+ActivationServices")]
cordl_type! {
    #[il2cpp("System.Runtime.Remoting.Activation", "ActivationServices", feature = "System+Runtime+Remoting+Activation+ActivationServices")]
    class ActivationServices: __il::Il2CppObject {
        methods {
            static fn Activate(proxy: __il::Gc<crate::System::Runtime::Remoting::Proxies::RemotingProxy>, ctorCall: __il::Gc<crate::System::Runtime::Remoting::Messaging::ConstructionCall>) -> __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessage>;
            static fn AllocateUninitializedClassInstance(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppObject>;
            static fn CreateConstructionCall(_cordl_type: __il::Gc<crate::System::Type>, activationUrl: __il::Gc<__il::Il2CppString>, activationAttributes: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<crate::System::Runtime::Remoting::Messaging::ConstructionCall>;
            static fn CreateInstanceFromMessage(ctorCall: __il::Gc<crate::System::Runtime::Remoting::Activation::IConstructionCallMessage>) -> __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessage>;
            static fn CreateProxyForType(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppObject>;
            static fn EnableProxyActivation(_cordl_type: __il::Gc<crate::System::Type>, enable: bool);
            static fn RemoteActivate(ctorCall: __il::Gc<crate::System::Runtime::Remoting::Activation::IConstructionCallMessage>) -> __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessage>;
            static fn get_ConstructionActivator() -> __il::Gc<crate::System::Runtime::Remoting::Activation::IActivator>;
        }
    }
}
