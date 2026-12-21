use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Remoting+Contexts+DynamicPropertyCollection")]
cordl_type! {
    #[il2cpp("System.Runtime.Remoting.Contexts", "DynamicPropertyCollection", feature = "System+Runtime+Remoting+Contexts+DynamicPropertyCollection")]
    class DynamicPropertyCollection: __il::Il2CppObject {
        fields {
            pub _properties: __il::Gc<crate::System::Collections::ArrayList>,
        }
        types {
            #[cfg(feature = "System+Runtime+Remoting+Contexts+DynamicPropertyCollection+DynamicPropertyReg")]
            pub DynamicPropertyReg = crate::System::Runtime::Remoting::Contexts::DynamicPropertyCollection_DynamicPropertyReg;
        }
        methods {
            inst fn FindProperty(name: __il::Gc<__il::Il2CppString>) -> i32;
            ctor fn New();
            inst fn NotifyMessage(start: bool, msg: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessage>, client_site: bool, _cordl_async: bool);
            inst fn RegisterDynamicProperty(prop: __il::Gc<crate::System::Runtime::Remoting::Contexts::IDynamicProperty>) -> bool;
            inst fn UnregisterDynamicProperty(name: __il::Gc<__il::Il2CppString>) -> bool;
            inst fn _ctor() = ".ctor";
            inst fn get_HasProperties() -> bool;
        }
    }
}
#[cfg(
    feature = "cordl_class_System+Runtime+Remoting+Contexts+DynamicPropertyCollection+DynamicPropertyReg"
)]
cordl_type! {
    #[il2cpp("System.Runtime.Remoting.Contexts", "DynamicPropertyCollection/DynamicPropertyReg", feature = "System+Runtime+Remoting+Contexts+DynamicPropertyCollection+DynamicPropertyReg")]
    class DynamicPropertyCollection_DynamicPropertyReg: __il::Il2CppObject {
        fields {
            pub Property: __il::Gc<crate::System::Runtime::Remoting::Contexts::IDynamicProperty>,
            pub Sink: __il::Gc<crate::System::Runtime::Remoting::Contexts::IDynamicMessageSink>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
