use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Remoting+Contexts+IContextAttribute")]
cordl_type! {
    #[il2cpp("System.Runtime.Remoting.Contexts", "IContextAttribute", feature = "System+Runtime+Remoting+Contexts+IContextAttribute")]
    interface IContextAttribute, contract = IContextAttribute_Methods {
        methods {
            virtual(0) fn GetPropertiesForNewContext(msg: __il::Gc<crate::System::Runtime::Remoting::Activation::IConstructionCallMessage>);
            virtual(1) fn IsContextOK(ctx: __il::Gc<crate::System::Runtime::Remoting::Contexts::Context>, msg: __il::Gc<crate::System::Runtime::Remoting::Activation::IConstructionCallMessage>) -> bool;
        }
    }
}
