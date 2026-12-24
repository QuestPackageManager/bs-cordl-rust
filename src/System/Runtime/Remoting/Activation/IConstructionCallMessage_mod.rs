use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Remoting+Activation+IConstructionCallMessage")]
cordl_type! {
    #[il2cpp("System.Runtime.Remoting.Activation", "IConstructionCallMessage", feature = "System+Runtime+Remoting+Activation+IConstructionCallMessage")]
    interface IConstructionCallMessage, contract = IConstructionCallMessage_Methods {
        implements {
            crate::System::Runtime::Remoting::Messaging::IMessage,
            crate::System::Runtime::Remoting::Messaging::IMethodCallMessage,
            crate::System::Runtime::Remoting::Messaging::IMethodMessage,
        }
        methods {
            virtual(0) fn get_ActivationType() -> __il::Gc<crate::System::Type>;
            virtual(1) fn get_ActivationTypeName() -> __il::Gc<__il::Il2CppString>;
            virtual(2) fn get_Activator() -> __il::Gc<crate::System::Runtime::Remoting::Activation::IActivator>;
            virtual(4) fn get_CallSiteActivationAttributes() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>;
            virtual(5) fn get_ContextProperties() -> __il::Gc<crate::System::Collections::IList>;
            virtual(3) fn set_Activator(value: __il::Gc<crate::System::Runtime::Remoting::Activation::IActivator>);
        }
    }
}
