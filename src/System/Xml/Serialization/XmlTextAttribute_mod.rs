use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Serialization+XmlTextAttribute")]
cordl_type! {
    #[il2cpp("System.Xml.Serialization", "XmlTextAttribute", feature = "System+Xml+Serialization+XmlTextAttribute")]
    class XmlTextAttribute: crate::System::Attribute {
        fields {
            pub dataType: __il::Gc<__il::Il2CppString>,
            pub _cordl_type: __il::Gc<crate::System::Type>,
        }
        methods {
            inst fn AddKeyHash(sb: __il::Gc<crate::System::Text::StringBuilder>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_DataType() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Type() -> __il::Gc<crate::System::Type>;
        }
    }
}
