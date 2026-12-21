use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+AttributeData")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "AttributeData", feature = "System+Runtime+Serialization+AttributeData")]
    class AttributeData: __il::Il2CppObject {
        fields {
            pub prefix: __il::Gc<__il::Il2CppString>,
            pub ns: __il::Gc<__il::Il2CppString>,
            pub localName: __il::Gc<__il::Il2CppString>,
            pub value: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
