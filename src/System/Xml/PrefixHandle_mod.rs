use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+PrefixHandle")]
cordl_type! {
    #[il2cpp("System.Xml", "PrefixHandle", feature = "System+Xml+PrefixHandle")]
    class PrefixHandle: __il::Il2CppObject {
        fields {
            pub bufferReader: __il::Gc<crate::System::Xml::XmlBufferReader>,
            pub _cordl_type: crate::System::Xml::PrefixHandleType,
            pub offset: i32,
            pub length: i32,
        }
        methods {
            inst fn CompareTo(that: __il::Gc<crate::System::Xml::PrefixHandle>) -> i32;
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            inst fn Equals2_Il2CppString1(prefix2: __il::Gc<__il::Il2CppString>) -> bool = "Equals2";
            inst fn Equals2_PrefixHandle0(prefix2: __il::Gc<crate::System::Xml::PrefixHandle>) -> bool = "Equals2";
            inst fn Equals2_XmlDictionaryString2(prefix2: __il::Gc<crate::System::Xml::XmlDictionaryString>) -> bool = "Equals2";
            static fn GetAlphaPrefix(index: i32) -> crate::System::Xml::PrefixHandleType;
            virtual(2) fn GetHashCode() -> i32;
            inst fn GetString_3() -> __il::Gc<__il::Il2CppString> = "GetString";
            inst fn GetString_ByRefMut_ByRefMut4(offset: __il::ByRefMut<i32>, length: __il::ByRefMut<i32>) -> __il::Gc<__il::Il2CppArray<u8>> = "GetString";
            static fn GetString_PrefixHandleType0(_cordl_type: crate::System::Xml::PrefixHandleType) -> __il::Gc<__il::Il2CppString> = "GetString";
            static fn GetString_PrefixHandleType_ByRefMut_ByRefMut1(_cordl_type: crate::System::Xml::PrefixHandleType, offset: __il::ByRefMut<i32>, length: __il::ByRefMut<i32>) -> __il::Gc<__il::Il2CppArray<u8>> = "GetString";
            inst fn GetString_XmlNameTable2(nameTable: __il::Gc<crate::System::Xml::XmlNameTable>) -> __il::Gc<__il::Il2CppString> = "GetString";
            ctor fn New(bufferReader: __il::Gc<crate::System::Xml::XmlBufferReader>);
            inst fn SetValue_PrefixHandle1(prefix: __il::Gc<crate::System::Xml::PrefixHandle>) = "SetValue";
            inst fn SetValue_PrefixHandleType0(_cordl_type: crate::System::Xml::PrefixHandleType) = "SetValue";
            inst fn SetValue_i32_i32_2(offset: i32, length: i32) = "SetValue";
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn TryGetShortPrefix(_cordl_type: __il::ByRefMut<crate::System::Xml::PrefixHandleType>) -> bool;
            inst fn _ctor(bufferReader: __il::Gc<crate::System::Xml::XmlBufferReader>) = ".ctor";
            inst fn get_IsEmpty() -> bool;
            inst fn get_IsXml() -> bool;
            inst fn get_IsXmlns() -> bool;
            static fn op_Equality_Il2CppString0(prefix1: __il::Gc<crate::System::Xml::PrefixHandle>, prefix2: __il::Gc<__il::Il2CppString>) -> bool = "op_Equality";
            static fn op_Equality_PrefixHandle2(prefix1: __il::Gc<crate::System::Xml::PrefixHandle>, prefix2: __il::Gc<crate::System::Xml::PrefixHandle>) -> bool = "op_Equality";
            static fn op_Equality_XmlDictionaryString1(prefix1: __il::Gc<crate::System::Xml::PrefixHandle>, prefix2: __il::Gc<crate::System::Xml::XmlDictionaryString>) -> bool = "op_Equality";
        }
    }
}
