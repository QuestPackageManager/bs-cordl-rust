use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+XmlAtomicValue")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "XmlAtomicValue", feature = "System+Xml+Schema+XmlAtomicValue")]
    class XmlAtomicValue: crate::System::Xml::XPath::XPathItem {
        implements {
            crate::System::ICloneable,
        }
        fields {
            pub xmlType: __il::Gc<crate::System::Xml::Schema::XmlSchemaType>,
            pub objVal: __il::Gc<__il::Il2CppObject>,
            pub clrType: crate::System::TypeCode,
            pub unionVal: crate::System::Xml::Schema::XmlAtomicValue_Union,
            pub nsPrefix: __il::Gc<crate::System::Xml::Schema::XmlAtomicValue_NamespacePrefixForQName>,
        }
        types {
            #[cfg(feature = "System+Xml+Schema+XmlAtomicValue+NamespacePrefixForQName")]
            pub NamespacePrefixForQName = crate::System::Xml::Schema::XmlAtomicValue_NamespacePrefixForQName;
            #[cfg(feature = "System+Xml+Schema+XmlAtomicValue+Union")]
            pub Union = crate::System::Xml::Schema::XmlAtomicValue_Union;
        }
        methods {
            inst fn GetPrefixFromQName(value: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            ctor fn New_DateTime1(xmlType: __il::Gc<crate::System::Xml::Schema::XmlSchemaType>, value: crate::System::DateTime);
            ctor fn New_Il2CppObject7(xmlType: __il::Gc<crate::System::Xml::Schema::XmlSchemaType>, value: __il::Gc<__il::Il2CppObject>);
            ctor fn New_Il2CppObject_IXmlNamespaceResolver8(xmlType: __il::Gc<crate::System::Xml::Schema::XmlSchemaType>, value: __il::Gc<__il::Il2CppObject>, nsResolver: __il::Gc<crate::System::Xml::IXmlNamespaceResolver>);
            ctor fn New_Il2CppString5(xmlType: __il::Gc<crate::System::Xml::Schema::XmlSchemaType>, value: __il::Gc<__il::Il2CppString>);
            ctor fn New_Il2CppString_IXmlNamespaceResolver6(xmlType: __il::Gc<crate::System::Xml::Schema::XmlSchemaType>, value: __il::Gc<__il::Il2CppString>, nsResolver: __il::Gc<crate::System::Xml::IXmlNamespaceResolver>);
            ctor fn New__cordl_bool0(xmlType: __il::Gc<crate::System::Xml::Schema::XmlSchemaType>, value: bool);
            ctor fn New_f64_2(xmlType: __il::Gc<crate::System::Xml::Schema::XmlSchemaType>, value: f64);
            ctor fn New_i32_3(xmlType: __il::Gc<crate::System::Xml::Schema::XmlSchemaType>, value: i32);
            ctor fn New_i64_4(xmlType: __il::Gc<crate::System::Xml::Schema::XmlSchemaType>, value: i64);
            inst fn System_ICloneable_Clone() -> __il::Gc<__il::Il2CppObject> = "System.ICloneable.Clone";
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            virtual(14) fn ValueAs(_cordl_type: __il::Gc<crate::System::Type>, nsResolver: __il::Gc<crate::System::Xml::IXmlNamespaceResolver>) -> __il::Gc<__il::Il2CppObject>;
            inst fn _ctor_DateTime1(xmlType: __il::Gc<crate::System::Xml::Schema::XmlSchemaType>, value: crate::System::DateTime) = ".ctor";
            inst fn _ctor_Il2CppObject7(xmlType: __il::Gc<crate::System::Xml::Schema::XmlSchemaType>, value: __il::Gc<__il::Il2CppObject>) = ".ctor";
            inst fn _ctor_Il2CppObject_IXmlNamespaceResolver8(xmlType: __il::Gc<crate::System::Xml::Schema::XmlSchemaType>, value: __il::Gc<__il::Il2CppObject>, nsResolver: __il::Gc<crate::System::Xml::IXmlNamespaceResolver>) = ".ctor";
            inst fn _ctor_Il2CppString5(xmlType: __il::Gc<crate::System::Xml::Schema::XmlSchemaType>, value: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_Il2CppString_IXmlNamespaceResolver6(xmlType: __il::Gc<crate::System::Xml::Schema::XmlSchemaType>, value: __il::Gc<__il::Il2CppString>, nsResolver: __il::Gc<crate::System::Xml::IXmlNamespaceResolver>) = ".ctor";
            inst fn _ctor__cordl_bool0(xmlType: __il::Gc<crate::System::Xml::Schema::XmlSchemaType>, value: bool) = ".ctor";
            inst fn _ctor_f64_2(xmlType: __il::Gc<crate::System::Xml::Schema::XmlSchemaType>, value: f64) = ".ctor";
            inst fn _ctor_i32_3(xmlType: __il::Gc<crate::System::Xml::Schema::XmlSchemaType>, value: i32) = ".ctor";
            inst fn _ctor_i64_4(xmlType: __il::Gc<crate::System::Xml::Schema::XmlSchemaType>, value: i64) = ".ctor";
            virtual(6) fn get_TypedValue() -> __il::Gc<__il::Il2CppObject>;
            virtual(5) fn get_Value() -> __il::Gc<__il::Il2CppString>;
            virtual(8) fn get_ValueAsBoolean() -> bool;
            virtual(9) fn get_ValueAsDateTime() -> crate::System::DateTime;
            virtual(10) fn get_ValueAsDouble() -> f64;
            virtual(11) fn get_ValueAsInt() -> i32;
            virtual(12) fn get_ValueAsLong() -> i64;
            virtual(7) fn get_ValueType() -> __il::Gc<crate::System::Type>;
            virtual(4) fn get_XmlType() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaType>;
        }
    }
}
#[cfg(feature = "cordl_class_System+Xml+Schema+XmlAtomicValue+NamespacePrefixForQName")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "XmlAtomicValue/NamespacePrefixForQName", feature = "System+Xml+Schema+XmlAtomicValue+NamespacePrefixForQName")]
    class XmlAtomicValue_NamespacePrefixForQName: __il::Il2CppObject {
        implements {
            crate::System::Xml::IXmlNamespaceResolver,
        }
        fields {
            pub prefix: __il::Gc<__il::Il2CppString>,
            pub ns: __il::Gc<__il::Il2CppString>,
        }
        methods {
            inst fn GetNamespacesInScope(scope: crate::System::Xml::XmlNamespaceScope) -> __il::Gc<crate::System::Collections::Generic::IDictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppString>>>;
            inst fn LookupNamespace(prefix: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            inst fn LookupPrefix(namespaceName: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            ctor fn New(prefix: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(prefix: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+Xml+Schema+XmlAtomicValue+Union")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "XmlAtomicValue/Union", feature = "System+Xml+Schema+XmlAtomicValue+Union")]
    struct XmlAtomicValue_Union, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<8, u64>,
        }
        accessors {
            unsafe fn boolVal, set_boolVal: bool = 0x0;
            safe fn dblVal, set_dblVal: f64 = 0x0;
            safe fn i64Val, set_i64Val: i64 = 0x0;
            safe fn i32Val, set_i32Val: i32 = 0x0;
            unsafe fn dtVal, set_dtVal: crate::System::DateTime = 0x0;
        }
    }
}
