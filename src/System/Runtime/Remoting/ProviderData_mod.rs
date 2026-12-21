use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Remoting+ProviderData")]
cordl_type! {
    #[il2cpp("System.Runtime.Remoting", "ProviderData", feature = "System+Runtime+Remoting+ProviderData")]
    class ProviderData: __il::Il2CppObject {
        fields {
            pub Ref: __il::Gc<__il::Il2CppString>,
            pub Type: __il::Gc<__il::Il2CppString>,
            pub Id: __il::Gc<__il::Il2CppString>,
            pub CustomProperties: __il::Gc<crate::System::Collections::Hashtable>,
            pub CustomData: __il::Gc<crate::System::Collections::IList>,
        }
        methods {
            inst fn CopyFrom(other: __il::Gc<crate::System::Runtime::Remoting::ProviderData>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
