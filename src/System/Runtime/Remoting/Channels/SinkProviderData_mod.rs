use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Remoting+Channels+SinkProviderData")]
cordl_type! {
    #[il2cpp("System.Runtime.Remoting.Channels", "SinkProviderData", feature = "System+Runtime+Remoting+Channels+SinkProviderData")]
    class SinkProviderData: __il::Il2CppObject {
        fields {
            pub sinkName: __il::Gc<__il::Il2CppString>,
            pub children: __il::Gc<crate::System::Collections::ArrayList>,
            pub properties: __il::Gc<crate::System::Collections::Hashtable>,
        }
        methods {
            ctor fn New(name: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(name: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_Children() -> __il::Gc<crate::System::Collections::IList>;
            inst fn get_Properties() -> __il::Gc<crate::System::Collections::IDictionary>;
        }
    }
}
