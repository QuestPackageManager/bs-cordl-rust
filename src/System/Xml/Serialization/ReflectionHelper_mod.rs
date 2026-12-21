use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Serialization+ReflectionHelper")]
cordl_type! {
    #[il2cpp("System.Xml.Serialization", "ReflectionHelper", feature = "System+Xml+Serialization+ReflectionHelper")]
    class ReflectionHelper: __il::Il2CppObject {
        fields {
            pub _clrTypes: __il::Gc<crate::System::Collections::Hashtable>,
            pub _schemaTypes: __il::Gc<crate::System::Collections::Hashtable>,
        }
        methods {
            static fn CheckSerializableType(_cordl_type: __il::Gc<crate::System::Type>, allowPrivateConstructors: bool);
            inst fn GetRegisteredClrType(_cordl_type: __il::Gc<crate::System::Type>, ns: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Xml::Serialization::XmlTypeMapping>;
            inst fn GetRegisteredSchemaType(xmlType: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Xml::Serialization::XmlTypeMapping>;
            ctor fn New();
            inst fn RegisterClrType(map: __il::Gc<crate::System::Xml::Serialization::XmlTypeMapping>, _cordl_type: __il::Gc<crate::System::Type>, ns: __il::Gc<__il::Il2CppString>);
            inst fn RegisterSchemaType(map: __il::Gc<crate::System::Xml::Serialization::XmlTypeMapping>, xmlType: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>);
            inst fn _ctor() = ".ctor";
        }
    }
}
