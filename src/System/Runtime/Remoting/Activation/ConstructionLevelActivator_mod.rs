use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Remoting+Activation+ConstructionLevelActivator")]
cordl_type! {
    #[il2cpp("System.Runtime.Remoting.Activation", "ConstructionLevelActivator", feature = "System+Runtime+Remoting+Activation+ConstructionLevelActivator")]
    class ConstructionLevelActivator: __il::Il2CppObject {
        implements {
            crate::System::Runtime::Remoting::Activation::IActivator,
        }
        methods {
            inst fn Activate(msg: __il::Gc<crate::System::Runtime::Remoting::Activation::IConstructionCallMessage>) -> __il::Gc<crate::System::Runtime::Remoting::Activation::IConstructionReturnMessage>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_NextActivator() -> __il::Gc<crate::System::Runtime::Remoting::Activation::IActivator>;
        }
    }
}
