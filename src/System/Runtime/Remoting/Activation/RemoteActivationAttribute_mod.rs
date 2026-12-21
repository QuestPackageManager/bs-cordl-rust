use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Remoting+Activation+RemoteActivationAttribute")]
cordl_type! {
    #[il2cpp("System.Runtime.Remoting.Activation", "RemoteActivationAttribute", feature = "System+Runtime+Remoting+Activation+RemoteActivationAttribute")]
    class RemoteActivationAttribute: crate::System::Attribute {
        implements {
            crate::System::Runtime::Remoting::Contexts::IContextAttribute,
        }
        fields {
            pub _contextProperties: __il::Gc<crate::System::Collections::IList>,
        }
        methods {
            inst fn GetPropertiesForNewContext(ctor: __il::Gc<crate::System::Runtime::Remoting::Activation::IConstructionCallMessage>);
            inst fn IsContextOK(ctx: __il::Gc<crate::System::Runtime::Remoting::Contexts::Context>, ctor: __il::Gc<crate::System::Runtime::Remoting::Activation::IConstructionCallMessage>) -> bool;
            ctor fn New(contextProperties: __il::Gc<crate::System::Collections::IList>);
            inst fn _ctor(contextProperties: __il::Gc<crate::System::Collections::IList>) = ".ctor";
        }
    }
}
