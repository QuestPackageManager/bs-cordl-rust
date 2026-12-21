use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Remoting+Activation+AppDomainLevelActivator")]
cordl_type! {
    #[il2cpp("System.Runtime.Remoting.Activation", "AppDomainLevelActivator", feature = "System+Runtime+Remoting+Activation+AppDomainLevelActivator")]
    class AppDomainLevelActivator: __il::Il2CppObject {
        implements {
            crate::System::Runtime::Remoting::Activation::IActivator,
        }
        fields {
            pub _activationUrl: __il::Gc<__il::Il2CppString>,
            pub _next: __il::Gc<crate::System::Runtime::Remoting::Activation::IActivator>,
        }
        methods {
            inst fn Activate(ctorCall: __il::Gc<crate::System::Runtime::Remoting::Activation::IConstructionCallMessage>) -> __il::Gc<crate::System::Runtime::Remoting::Activation::IConstructionReturnMessage>;
            ctor fn New(activationUrl: __il::Gc<__il::Il2CppString>, next: __il::Gc<crate::System::Runtime::Remoting::Activation::IActivator>);
            inst fn _ctor(activationUrl: __il::Gc<__il::Il2CppString>, next: __il::Gc<crate::System::Runtime::Remoting::Activation::IActivator>) = ".ctor";
            inst fn get_NextActivator() -> __il::Gc<crate::System::Runtime::Remoting::Activation::IActivator>;
        }
    }
}
