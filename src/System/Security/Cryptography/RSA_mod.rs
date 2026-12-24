use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+Cryptography+RSA")]
cordl_type! {
    #[il2cpp("System.Security.Cryptography", "RSA", feature = "System+Security+Cryptography+RSA")]
    class RSA: crate::System::Security::Cryptography::AsymmetricAlgorithm, contract = RSA_Methods {
        methods {
            static fn Create() -> __il::Gc<crate::System::Security::Cryptography::RSA>;
            virtual(10) fn EncryptValue(rgb: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<u8>>;
            abstract(11) fn ExportParameters(includePrivateParameters: bool) -> crate::System::Security::Cryptography::RSAParameters;
            virtual(8) fn FromXmlString(xmlString: __il::Gc<__il::Il2CppString>);
            abstract(12) fn ImportParameters(parameters: crate::System::Security::Cryptography::RSAParameters);
            ctor fn New();
            virtual(9) fn ToXmlString(includePrivateParameters: bool) -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor() = ".ctor";
        }
    }
}
