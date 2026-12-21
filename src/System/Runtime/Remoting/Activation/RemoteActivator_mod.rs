use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Remoting+Activation+RemoteActivator")]
cordl_type! {
    #[il2cpp("System.Runtime.Remoting.Activation", "RemoteActivator", feature = "System+Runtime+Remoting+Activation+RemoteActivator")]
    class RemoteActivator: crate::System::MarshalByRefObject {
        implements {
            crate::System::Runtime::Remoting::Activation::IActivator,
        }
        methods {
            inst fn Activate(msg: __il::Gc<crate::System::Runtime::Remoting::Activation::IConstructionCallMessage>) -> __il::Gc<crate::System::Runtime::Remoting::Activation::IConstructionReturnMessage>;
            inst fn get_NextActivator() -> __il::Gc<crate::System::Runtime::Remoting::Activation::IActivator>;
        }
    }
}
