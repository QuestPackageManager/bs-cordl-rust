use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Remoting+Activation+ContextLevelActivator")]
cordl_type! {
    #[il2cpp("System.Runtime.Remoting.Activation", "ContextLevelActivator", feature = "System+Runtime+Remoting+Activation+ContextLevelActivator")]
    class ContextLevelActivator: __il::Il2CppObject {
        implements {
            crate::System::Runtime::Remoting::Activation::IActivator,
        }
        fields {
            pub m_NextActivator: __il::Gc<crate::System::Runtime::Remoting::Activation::IActivator>,
        }
        methods {
            inst fn Activate(ctorCall: __il::Gc<crate::System::Runtime::Remoting::Activation::IConstructionCallMessage>) -> __il::Gc<crate::System::Runtime::Remoting::Activation::IConstructionReturnMessage>;
            ctor fn New(next: __il::Gc<crate::System::Runtime::Remoting::Activation::IActivator>);
            inst fn _ctor(next: __il::Gc<crate::System::Runtime::Remoting::Activation::IActivator>) = ".ctor";
            inst fn get_NextActivator() -> __il::Gc<crate::System::Runtime::Remoting::Activation::IActivator>;
        }
    }
}
