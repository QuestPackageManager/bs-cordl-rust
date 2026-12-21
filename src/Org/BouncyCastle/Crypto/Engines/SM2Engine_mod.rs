use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Engines+SM2Engine")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Engines", "SM2Engine", feature = "Org+BouncyCastle+Crypto+Engines+SM2Engine")]
    class SM2Engine: __il::Il2CppObject {
        fields {
            pub mDigest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>,
            pub mForEncryption: bool,
            pub mECKey: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ECKeyParameters>,
            pub mECParams: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ECDomainParameters>,
            pub mCurveLength: i32,
            pub mRandom: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>,
        }
        methods {
            inst fn AddFieldElement(digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>, v: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>);
            virtual(6) fn CreateBasePointMultiplier() -> __il::Gc<crate::Org::BouncyCastle::Math::EC::Multiplier::ECMultiplier>;
            inst fn Decrypt(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, inLen: i32) -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn Encrypt(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, inLen: i32) -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(4) fn Init(forEncryption: bool, param: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>);
            inst fn Kdf(digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>, c1: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>, encData: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New_0();
            ctor fn New_IDigest1(digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>);
            inst fn NextK() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            inst fn NotEncrypted(encData: __il::Gc<__il::Il2CppArray<u8>>, input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32) -> bool;
            virtual(5) fn ProcessBlock(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, inLen: i32) -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn Xor(data: __il::Gc<__il::Il2CppArray<u8>>, kdfOut: __il::Gc<__il::Il2CppArray<u8>>, dOff: i32, dRemaining: i32);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_IDigest1(digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>) = ".ctor";
        }
    }
}
