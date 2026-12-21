use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+AttributePSVIInfo")]
cordl_type! {
    #[il2cpp("System.Xml", "AttributePSVIInfo", feature = "System+Xml+AttributePSVIInfo")]
    class AttributePSVIInfo: __il::Il2CppObject {
        fields {
            pub localName: __il::Gc<__il::Il2CppString>,
            pub namespaceUri: __il::Gc<__il::Il2CppString>,
            pub typedAttributeValue: __il::Gc<__il::Il2CppObject>,
            pub attributeSchemaInfo: __il::Gc<crate::System::Xml::Schema::XmlSchemaInfo>,
        }
        methods {
            ctor fn New();
            inst fn Reset();
            inst fn _ctor() = ".ctor";
        }
    }
}
