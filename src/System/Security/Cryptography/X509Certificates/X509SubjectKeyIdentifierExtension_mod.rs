use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_System+Security+Cryptography+X509Certificates+X509SubjectKeyIdentifierExtension"
)]
cordl_type! {
    #[il2cpp("System.Security.Cryptography.X509Certificates", "X509SubjectKeyIdentifierExtension", feature = "System+Security+Cryptography+X509Certificates+X509SubjectKeyIdentifierExtension")]
    class X509SubjectKeyIdentifierExtension: crate::System::Security::Cryptography::X509Certificates::X509Extension {
        fields {
            pub _subjectKeyIdentifier: __il::Gc<__il::Il2CppArray<u8>>,
            pub _ski: __il::Gc<__il::Il2CppString>,
            pub _status: crate::System::Security::Cryptography::AsnDecodeStatus,
        }
        consts {
            friendlyName: &'static str = "Subject Key Identifier";
            oid: &'static str = "2.5.29.14";
        }
        methods {
            virtual(4) fn CopyFrom(asnEncodedData: __il::Gc<crate::System::Security::Cryptography::AsnEncodedData>);
            inst fn Decode(extension: __il::Gc<__il::Il2CppArray<u8>>) -> crate::System::Security::Cryptography::AsnDecodeStatus;
            inst fn Encode() -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn FromHex(hex: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn FromHexChar(c: __il::Il2CppChar) -> u8;
            static fn FromHexChars(c1: __il::Il2CppChar, c2: __il::Il2CppChar) -> u8;
            ctor fn New_0();
            ctor fn New_AsnEncodedData__cordl_bool1(encodedSubjectKeyIdentifier: __il::Gc<crate::System::Security::Cryptography::AsnEncodedData>, critical: bool);
            ctor fn New_Il2CppArray__cordl_bool2(subjectKeyIdentifier: __il::Gc<__il::Il2CppArray<u8>>, critical: bool);
            ctor fn New_Il2CppString__cordl_bool3(subjectKeyIdentifier: __il::Gc<__il::Il2CppString>, critical: bool);
            ctor fn New_PublicKey_X509SubjectKeyIdentifierHashAlgorithm__cordl_bool5(key: __il::Gc<crate::System::Security::Cryptography::X509Certificates::PublicKey>, algorithm: crate::System::Security::Cryptography::X509Certificates::X509SubjectKeyIdentifierHashAlgorithm, critical: bool);
            ctor fn New_PublicKey__cordl_bool4(key: __il::Gc<crate::System::Security::Cryptography::X509Certificates::PublicKey>, critical: bool);
            virtual(6) fn ToString(multiLine: bool) -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_AsnEncodedData__cordl_bool1(encodedSubjectKeyIdentifier: __il::Gc<crate::System::Security::Cryptography::AsnEncodedData>, critical: bool) = ".ctor";
            inst fn _ctor_Il2CppArray__cordl_bool2(subjectKeyIdentifier: __il::Gc<__il::Il2CppArray<u8>>, critical: bool) = ".ctor";
            inst fn _ctor_Il2CppString__cordl_bool3(subjectKeyIdentifier: __il::Gc<__il::Il2CppString>, critical: bool) = ".ctor";
            inst fn _ctor_PublicKey_X509SubjectKeyIdentifierHashAlgorithm__cordl_bool5(key: __il::Gc<crate::System::Security::Cryptography::X509Certificates::PublicKey>, algorithm: crate::System::Security::Cryptography::X509Certificates::X509SubjectKeyIdentifierHashAlgorithm, critical: bool) = ".ctor";
            inst fn _ctor_PublicKey__cordl_bool4(key: __il::Gc<crate::System::Security::Cryptography::X509Certificates::PublicKey>, critical: bool) = ".ctor";
            inst fn get_SubjectKeyIdentifier() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
