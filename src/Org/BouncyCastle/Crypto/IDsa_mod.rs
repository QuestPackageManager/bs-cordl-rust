use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+IDsa")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto", "IDsa", feature = "Org+BouncyCastle+Crypto+IDsa")]
    interface IDsa, contract = IDsa_Methods {
        methods {
            virtual(2) fn GenerateSignature(message: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Math::BigInteger>>>;
            virtual(1) fn Init(forSigning: bool, parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>);
            virtual(3) fn VerifySignature(message: __il::Gc<__il::Il2CppArray<u8>>, r: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, s: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> bool;
            virtual(0) fn get_AlgorithmName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
