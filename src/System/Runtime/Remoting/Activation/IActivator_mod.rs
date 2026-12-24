use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Remoting+Activation+IActivator")]
cordl_type! {
    #[il2cpp("System.Runtime.Remoting.Activation", "IActivator", feature = "System+Runtime+Remoting+Activation+IActivator")]
    interface IActivator, contract = IActivator_Methods {
        methods {
            virtual(1) fn Activate(msg: __il::Gc<crate::System::Runtime::Remoting::Activation::IConstructionCallMessage>) -> __il::Gc<crate::System::Runtime::Remoting::Activation::IConstructionReturnMessage>;
            virtual(0) fn get_NextActivator() -> __il::Gc<crate::System::Runtime::Remoting::Activation::IActivator>;
        }
    }
}
