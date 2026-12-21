use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+TypedObject")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "TypedObject", feature = "System+Xml+Schema+TypedObject")]
    class TypedObject: __il::Il2CppObject {
        fields {
            pub dstruct: __il::Gc<crate::System::Xml::Schema::TypedObject_DecimalStruct>,
            pub ovalue: __il::Gc<__il::Il2CppObject>,
            pub svalue: __il::Gc<__il::Il2CppString>,
            pub xsdtype: __il::Gc<crate::System::Xml::Schema::XmlSchemaDatatype>,
            pub dim: i32,
            pub isList: bool,
        }
        types {
            #[cfg(feature = "System+Xml+Schema+TypedObject+DecimalStruct")]
            pub DecimalStruct = crate::System::Xml::Schema::TypedObject_DecimalStruct;
        }
        methods {
            inst fn Equals(other: __il::Gc<crate::System::Xml::Schema::TypedObject>) -> bool;
            inst fn ListDValueEquals(other: __il::Gc<crate::System::Xml::Schema::TypedObject>) -> bool;
            ctor fn New(obj: __il::Gc<__il::Il2CppObject>, svalue: __il::Gc<__il::Il2CppString>, xsdtype: __il::Gc<crate::System::Xml::Schema::XmlSchemaDatatype>);
            inst fn SetDecimal();
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(obj: __il::Gc<__il::Il2CppObject>, svalue: __il::Gc<__il::Il2CppString>, xsdtype: __il::Gc<crate::System::Xml::Schema::XmlSchemaDatatype>) = ".ctor";
            inst fn get_Dim() -> i32;
            inst fn get_Dvalue() -> __il::Gc<__il::Il2CppArray<crate::System::Decimal>>;
            inst fn get_IsDecimal() -> bool;
            inst fn get_IsList() -> bool;
            inst fn get_Type() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaDatatype>;
            inst fn get_Value() -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
#[cfg(feature = "cordl_class_System+Xml+Schema+TypedObject+DecimalStruct")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "TypedObject/DecimalStruct", feature = "System+Xml+Schema+TypedObject+DecimalStruct")]
    class TypedObject_DecimalStruct: __il::Il2CppObject {
        fields {
            pub isDecimal: bool,
            pub dvalue: __il::Gc<__il::Il2CppArray<crate::System::Decimal>>,
        }
        methods {
            ctor fn New_0();
            ctor fn New_i32_1(dim: i32);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_i32_1(dim: i32) = ".ctor";
            inst fn get_Dvalue() -> __il::Gc<__il::Il2CppArray<crate::System::Decimal>>;
            inst fn get_IsDecimal() -> bool;
            inst fn set_IsDecimal(value: bool);
        }
    }
}
