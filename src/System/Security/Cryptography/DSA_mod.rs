use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+Cryptography+DSA")]
cordl_type! {
    #[il2cpp("System.Security.Cryptography", "DSA", feature = "System+Security+Cryptography+DSA")]
    class DSA: crate::System::Security::Cryptography::AsymmetricAlgorithm, contract = DSA_Methods {
        methods {
            static fn Create() -> __il::Gc<crate::System::Security::Cryptography::DSA>;
            abstract(11) fn ExportParameters(includePrivateParameters: bool) -> crate::System::Security::Cryptography::DSAParameters;
            virtual(8) fn FromXmlString(xmlString: __il::Gc<__il::Il2CppString>);
            abstract(12) fn ImportParameters(parameters: crate::System::Security::Cryptography::DSAParameters);
            ctor fn New();
            virtual(9) fn ToXmlString(includePrivateParameters: bool) -> __il::Gc<__il::Il2CppString>;
            abstract(10) fn VerifySignature(rgbHash: __il::Gc<__il::Il2CppArray<u8>>, rgbSignature: __il::Gc<__il::Il2CppArray<u8>>) -> bool;
            inst fn _ctor() = ".ctor";
        }
    }
}
