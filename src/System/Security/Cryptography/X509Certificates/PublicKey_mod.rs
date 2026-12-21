use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+Cryptography+X509Certificates+PublicKey")]
cordl_type! {
    #[il2cpp("System.Security.Cryptography.X509Certificates", "PublicKey", feature = "System+Security+Cryptography+X509Certificates+PublicKey")]
    class PublicKey: __il::Il2CppObject {
        fields {
            pub _keyValue: __il::Gc<crate::System::Security::Cryptography::AsnEncodedData>,
            pub _params: __il::Gc<crate::System::Security::Cryptography::AsnEncodedData>,
            pub _oid: __il::Gc<crate::System::Security::Cryptography::Oid>,
        }
        methods {
            static fn DecodeDSA(rawPublicKey: __il::Gc<__il::Il2CppArray<u8>>, rawParameters: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<crate::System::Security::Cryptography::DSA>;
            static fn DecodeRSA(rawPublicKey: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<crate::System::Security::Cryptography::RSA>;
            static fn GetUnsignedBigInteger(integer: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<u8>>;
            ctor fn New(oid: __il::Gc<crate::System::Security::Cryptography::Oid>, parameters: __il::Gc<crate::System::Security::Cryptography::AsnEncodedData>, keyValue: __il::Gc<crate::System::Security::Cryptography::AsnEncodedData>);
            inst fn _ctor(oid: __il::Gc<crate::System::Security::Cryptography::Oid>, parameters: __il::Gc<crate::System::Security::Cryptography::AsnEncodedData>, keyValue: __il::Gc<crate::System::Security::Cryptography::AsnEncodedData>) = ".ctor";
            inst fn get_EncodedKeyValue() -> __il::Gc<crate::System::Security::Cryptography::AsnEncodedData>;
            inst fn get_EncodedParameters() -> __il::Gc<crate::System::Security::Cryptography::AsnEncodedData>;
            inst fn get_Key() -> __il::Gc<crate::System::Security::Cryptography::AsymmetricAlgorithm>;
            inst fn get_Oid() -> __il::Gc<crate::System::Security::Cryptography::Oid>;
        }
    }
}
