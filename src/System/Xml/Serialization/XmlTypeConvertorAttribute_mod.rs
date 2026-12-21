use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Serialization+XmlTypeConvertorAttribute")]
cordl_type! {
    #[il2cpp("System.Xml.Serialization", "XmlTypeConvertorAttribute", feature = "System+Xml+Serialization+XmlTypeConvertorAttribute")]
    class XmlTypeConvertorAttribute: crate::System::Attribute {
        fields {
            pub _Method_k__BackingField: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(method: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(method: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_Method() -> __il::Gc<__il::Il2CppString>;
            inst fn set_Method(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
