use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+ElementData")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "ElementData", feature = "System+Runtime+Serialization+ElementData")]
    class ElementData: __il::Il2CppObject {
        fields {
            pub localName: __il::Gc<__il::Il2CppString>,
            pub ns: __il::Gc<__il::Il2CppString>,
            pub prefix: __il::Gc<__il::Il2CppString>,
            pub attributeCount: i32,
            pub attributes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Runtime::Serialization::AttributeData>>>,
            pub dataNode: __il::Gc<crate::System::Runtime::Serialization::IDataNode>,
            pub childElementIndex: i32,
        }
        methods {
            inst fn AddAttribute(prefix: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>, name: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppString>);
            inst fn GrowAttributesIfNeeded();
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
