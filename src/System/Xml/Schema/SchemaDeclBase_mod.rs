use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+SchemaDeclBase")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "SchemaDeclBase", feature = "System+Xml+Schema+SchemaDeclBase")]
    class SchemaDeclBase: __il::Il2CppObject, contract = SchemaDeclBase_Methods {
        fields {
            pub name: __il::Gc<crate::System::Xml::XmlQualifiedName>,
            pub prefix: __il::Gc<__il::Il2CppString>,
            pub isDeclaredInExternal: bool,
            pub presence: crate::System::Xml::Schema::SchemaDeclBase_Use,
            pub schemaType: __il::Gc<crate::System::Xml::Schema::XmlSchemaType>,
            pub datatype: __il::Gc<crate::System::Xml::Schema::XmlSchemaDatatype>,
            pub defaultValueRaw: __il::Gc<__il::Il2CppString>,
            pub defaultValueTyped: __il::Gc<__il::Il2CppObject>,
            pub maxLength: i64,
            pub minLength: i64,
            pub values: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>,
        }
        types {
            #[cfg(feature = "System+Xml+Schema+SchemaDeclBase+Use")]
            pub Use = crate::System::Xml::Schema::SchemaDeclBase_Use;
        }
        methods {
            inst fn AddValue(value: __il::Gc<__il::Il2CppString>);
            inst fn CheckEnumeration(pVal: __il::Gc<__il::Il2CppObject>) -> bool;
            inst fn CheckValue(pVal: __il::Gc<__il::Il2CppObject>) -> bool;
            ctor fn New_1();
            ctor fn New_XmlQualifiedName_Il2CppString0(name: __il::Gc<crate::System::Xml::XmlQualifiedName>, prefix: __il::Gc<__il::Il2CppString>);
            inst fn _ctor_1() = ".ctor";
            inst fn _ctor_XmlQualifiedName_Il2CppString0(name: __il::Gc<crate::System::Xml::XmlQualifiedName>, prefix: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_Datatype() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaDatatype>;
            inst fn get_DefaultValueRaw() -> __il::Gc<__il::Il2CppString>;
            inst fn get_DefaultValueTyped() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_IsDeclaredInExternal() -> bool;
            inst fn get_MaxLength() -> i64;
            inst fn get_MinLength() -> i64;
            inst fn get_Name() -> __il::Gc<crate::System::Xml::XmlQualifiedName>;
            inst fn get_Prefix() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Presence() -> crate::System::Xml::Schema::SchemaDeclBase_Use;
            inst fn get_SchemaType() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaType>;
            inst fn get_Values() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>;
            inst fn set_Datatype(value: __il::Gc<crate::System::Xml::Schema::XmlSchemaDatatype>);
            inst fn set_DefaultValueRaw(value: __il::Gc<__il::Il2CppString>);
            inst fn set_DefaultValueTyped(value: __il::Gc<__il::Il2CppObject>);
            inst fn set_IsDeclaredInExternal(value: bool);
            inst fn set_MaxLength(value: i64);
            inst fn set_MinLength(value: i64);
            inst fn set_Name(value: __il::Gc<crate::System::Xml::XmlQualifiedName>);
            inst fn set_Prefix(value: __il::Gc<__il::Il2CppString>);
            inst fn set_Presence(value: crate::System::Xml::Schema::SchemaDeclBase_Use);
            inst fn set_SchemaType(value: __il::Gc<crate::System::Xml::Schema::XmlSchemaType>);
            inst fn set_Values(value: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>);
        }
    }
}
#[cfg(feature = "cordl_class_System+Xml+Schema+SchemaDeclBase+Use")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "SchemaDeclBase/Use")]
    enum SchemaDeclBase_Use: i32 {
        Default = 0i32,
        Fixed = 3i32,
        Implied = 2i32,
        Required = 1i32,
        RequiredFixed = 4i32,
    }
}
