use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+StringHandle")]
cordl_type! {
    #[il2cpp("System.Xml", "StringHandle", feature = "System+Xml+StringHandle")]
    class StringHandle: __il::Il2CppObject {
        fields {
            pub bufferReader: __il::Gc<crate::System::Xml::XmlBufferReader>,
            pub _cordl_type: crate::System::Xml::StringHandle_StringHandleType,
            pub key: i32,
            pub offset: i32,
            pub length: i32,
        }
        types {
            #[cfg(feature = "System+Xml+StringHandle+StringHandleType")]
            pub StringHandleType = crate::System::Xml::StringHandle_StringHandleType;
        }
        methods {
            inst fn CompareTo(that: __il::Gc<crate::System::Xml::StringHandle>) -> i32;
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            inst fn Equals2_Il2CppString2(s2: __il::Gc<__il::Il2CppString>) -> bool = "Equals2";
            inst fn Equals2_StringHandle4(s2: __il::Gc<crate::System::Xml::StringHandle>) -> bool = "Equals2";
            inst fn Equals2_XmlDictionaryString1(xmlString2: __il::Gc<crate::System::Xml::XmlDictionaryString>) -> bool = "Equals2";
            inst fn Equals2_i32_XmlBufferReader0(key2: i32, bufferReader2: __il::Gc<crate::System::Xml::XmlBufferReader>) -> bool = "Equals2";
            inst fn Equals2_i32_i32_XmlBufferReader3(offset2: i32, length2: i32, bufferReader2: __il::Gc<crate::System::Xml::XmlBufferReader>) -> bool = "Equals2";
            virtual(2) fn GetHashCode() -> i32;
            inst fn GetString_1() -> __il::Gc<__il::Il2CppString> = "GetString";
            inst fn GetString_ByRefMut_ByRefMut2(offset: __il::ByRefMut<i32>, length: __il::ByRefMut<i32>) -> __il::Gc<__il::Il2CppArray<u8>> = "GetString";
            inst fn GetString_XmlNameTable0(nameTable: __il::Gc<crate::System::Xml::XmlNameTable>) -> __il::Gc<__il::Il2CppString> = "GetString";
            ctor fn New(bufferReader: __il::Gc<crate::System::Xml::XmlBufferReader>);
            inst fn SetValue_StringHandle3(value: __il::Gc<crate::System::Xml::StringHandle>) = "SetValue";
            inst fn SetValue_i32_2(key: i32) = "SetValue";
            inst fn SetValue_i32_i32_0(offset: i32, length: i32) = "SetValue";
            inst fn SetValue_i32_i32__cordl_bool1(offset: i32, length: i32, escaped: bool) = "SetValue";
            inst fn ToPrefixHandle(prefix: __il::Gc<crate::System::Xml::PrefixHandle>);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn TryGetDictionaryString(value: __il::ByRefMut<__il::Gc<crate::System::Xml::XmlDictionaryString>>) -> bool;
            inst fn _ctor(bufferReader: __il::Gc<crate::System::Xml::XmlBufferReader>) = ".ctor";
            inst fn get_IsEmpty() -> bool;
            inst fn get_IsXmlns() -> bool;
            static fn op_Equality_Il2CppString1(s1: __il::Gc<crate::System::Xml::StringHandle>, s2: __il::Gc<__il::Il2CppString>) -> bool = "op_Equality";
            static fn op_Equality_StringHandle2(s1: __il::Gc<crate::System::Xml::StringHandle>, s2: __il::Gc<crate::System::Xml::StringHandle>) -> bool = "op_Equality";
            static fn op_Equality_XmlDictionaryString0(s1: __il::Gc<crate::System::Xml::StringHandle>, xmlString2: __il::Gc<crate::System::Xml::XmlDictionaryString>) -> bool = "op_Equality";
            static fn op_Inequality(s1: __il::Gc<crate::System::Xml::StringHandle>, s2: __il::Gc<__il::Il2CppString>) -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_System+Xml+StringHandle+StringHandleType")]
cordl_type! {
    #[il2cpp("System.Xml", "StringHandle/StringHandleType")]
    enum StringHandle_StringHandleType: i32 {
        ConstString = 3i32,
        Dictionary = 0i32,
        EscapedUTF8 = 2i32,
        UTF8 = 1i32,
    }
}
