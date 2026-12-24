use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+Cryptography+AsymmetricSignatureDeformatter")]
cordl_type! {
    #[il2cpp("System.Security.Cryptography", "AsymmetricSignatureDeformatter", feature = "System+Security+Cryptography+AsymmetricSignatureDeformatter")]
    class AsymmetricSignatureDeformatter: __il::Il2CppObject, contract = AsymmetricSignatureDeformatter_Methods {
        methods {
            ctor fn New();
            abstract(5) fn SetHashAlgorithm(strName: __il::Gc<__il::Il2CppString>);
            abstract(4) fn SetKey(key: __il::Gc<crate::System::Security::Cryptography::AsymmetricAlgorithm>);
            abstract(6) fn VerifySignature(rgbHash: __il::Gc<__il::Il2CppArray<u8>>, rgbSignature: __il::Gc<__il::Il2CppArray<u8>>) -> bool;
            inst fn _ctor() = ".ctor";
        }
    }
}
