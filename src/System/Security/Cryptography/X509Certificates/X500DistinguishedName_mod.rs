use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+Cryptography+X509Certificates+X500DistinguishedName")]
cordl_type! {
    #[il2cpp("System.Security.Cryptography.X509Certificates", "X500DistinguishedName", feature = "System+Security+Cryptography+X509Certificates+X500DistinguishedName")]
    class X500DistinguishedName: crate::System::Security::Cryptography::AsnEncodedData {
        fields {
            pub name: __il::Gc<__il::Il2CppString>,
            pub canonEncoding: __il::Gc<__il::Il2CppArray<u8>>,
        }
        methods {
            static fn AreEqual(name1: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X500DistinguishedName>, name2: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X500DistinguishedName>) -> bool;
            static fn Canonize(s: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            inst fn Decode(flag: crate::System::Security::Cryptography::X509Certificates::X500DistinguishedNameFlags) -> __il::Gc<__il::Il2CppString>;
            inst fn DecodeRawData();
            virtual(5) fn Format(multiLine: bool) -> __il::Gc<__il::Il2CppString>;
            static fn GetSeparator(flag: crate::System::Security::Cryptography::X509Certificates::X500DistinguishedNameFlags) -> __il::Gc<__il::Il2CppString>;
            ctor fn New(encodedDistinguishedName: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn _ctor(encodedDistinguishedName: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn get_Name() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
