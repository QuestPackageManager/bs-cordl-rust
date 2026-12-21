use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+Cryptography+AsnEncodedData")]
cordl_type! {
    #[il2cpp("System.Security.Cryptography", "AsnEncodedData", feature = "System+Security+Cryptography+AsnEncodedData")]
    class AsnEncodedData: __il::Il2CppObject {
        fields {
            pub _oid: __il::Gc<crate::System::Security::Cryptography::Oid>,
            pub _raw: __il::Gc<__il::Il2CppArray<u8>>,
        }
        methods {
            inst fn BasicConstraintsExtension(multiLine: bool) -> __il::Gc<__il::Il2CppString>;
            virtual(4) fn CopyFrom(asnEncodedData: __il::Gc<crate::System::Security::Cryptography::AsnEncodedData>);
            inst fn Default(multiLine: bool) -> __il::Gc<__il::Il2CppString>;
            inst fn EnhancedKeyUsageExtension(multiLine: bool) -> __il::Gc<__il::Il2CppString>;
            virtual(5) fn Format(multiLine: bool) -> __il::Gc<__il::Il2CppString>;
            inst fn KeyUsageExtension(multiLine: bool) -> __il::Gc<__il::Il2CppString>;
            inst fn NetscapeCertType(multiLine: bool) -> __il::Gc<__il::Il2CppString>;
            ctor fn New_0();
            ctor fn New_AsnEncodedData3(asnEncodedData: __il::Gc<crate::System::Security::Cryptography::AsnEncodedData>);
            ctor fn New_Il2CppString_Il2CppArray1(oid: __il::Gc<__il::Il2CppString>, rawData: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New_Oid_Il2CppArray2(oid: __il::Gc<crate::System::Security::Cryptography::Oid>, rawData: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn SubjectAltName(multiLine: bool) -> __il::Gc<__il::Il2CppString>;
            inst fn SubjectKeyIdentifierExtension(multiLine: bool) -> __il::Gc<__il::Il2CppString>;
            virtual(6) fn ToString(multiLine: bool) -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_AsnEncodedData3(asnEncodedData: __il::Gc<crate::System::Security::Cryptography::AsnEncodedData>) = ".ctor";
            inst fn _ctor_Il2CppString_Il2CppArray1(oid: __il::Gc<__il::Il2CppString>, rawData: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn _ctor_Oid_Il2CppArray2(oid: __il::Gc<crate::System::Security::Cryptography::Oid>, rawData: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn get_Oid() -> __il::Gc<crate::System::Security::Cryptography::Oid>;
            inst fn get_RawData() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn set_Oid(value: __il::Gc<crate::System::Security::Cryptography::Oid>);
            inst fn set_RawData(value: __il::Gc<__il::Il2CppArray<u8>>);
        }
    }
}
