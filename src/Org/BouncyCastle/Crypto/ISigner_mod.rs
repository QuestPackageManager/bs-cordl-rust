use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+ISigner")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto", "ISigner", feature = "Org+BouncyCastle+Crypto+ISigner")]
    interface ISigner, contract = ISigner_Methods {
        methods {
            virtual(3) fn BlockUpdate(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, length: i32);
            virtual(4) fn GenerateSignature() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(1) fn Init(forSigning: bool, parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>);
            virtual(6) fn Reset();
            virtual(2) fn Update(input: u8);
            virtual(5) fn VerifySignature(signature: __il::Gc<__il::Il2CppArray<u8>>) -> bool;
            virtual(0) fn get_AlgorithmName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
