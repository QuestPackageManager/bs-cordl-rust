use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+XsdSimpleValue")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "XsdSimpleValue", feature = "System+Xml+Schema+XsdSimpleValue")]
    class XsdSimpleValue: __il::Il2CppObject {
        fields {
            pub xmlType: __il::Gc<crate::System::Xml::Schema::XmlSchemaSimpleType>,
            pub typedValue: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            ctor fn New(st: __il::Gc<crate::System::Xml::Schema::XmlSchemaSimpleType>, value: __il::Gc<__il::Il2CppObject>);
            inst fn _ctor(st: __il::Gc<crate::System::Xml::Schema::XmlSchemaSimpleType>, value: __il::Gc<__il::Il2CppObject>) = ".ctor";
            inst fn get_TypedValue() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_XmlType() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaSimpleType>;
        }
    }
}
