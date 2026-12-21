use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Agreement+SM2KeyExchange")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Agreement", "SM2KeyExchange", feature = "Org+BouncyCastle+Crypto+Agreement+SM2KeyExchange")]
    class SM2KeyExchange: __il::Il2CppObject {
        fields {
            pub mDigest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>,
            pub mUserID: __il::Gc<__il::Il2CppArray<u8>>,
            pub mStaticKey: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ECPrivateKeyParameters>,
            pub mStaticPubPoint: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>,
            pub mEphemeralPubPoint: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>,
            pub mECParams: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ECDomainParameters>,
            pub mW: i32,
            pub mEphemeralKey: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ECPrivateKeyParameters>,
            pub mInitiator: bool,
        }
        methods {
            inst fn AddFieldElement(digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>, v: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>);
            inst fn AddUserID(digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>, userID: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn CalculateInnerHash(digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>, u: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>, za: __il::Gc<__il::Il2CppArray<u8>>, zb: __il::Gc<__il::Il2CppArray<u8>>, p1: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>, p2: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>) -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(5) fn CalculateKey(kLen: i32, pubParam: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>) -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(6) fn CalculateKeyWithConfirmation(kLen: i32, confirmationTag: __il::Gc<__il::Il2CppArray<u8>>, pubParam: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppArray<u8>>>>;
            virtual(7) fn CalculateU(otherPub: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::SM2KeyExchangePublicParameters>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>;
            inst fn GetZ(digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>, userID: __il::Gc<__il::Il2CppArray<u8>>, pubPoint: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>) -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(4) fn Init(privParam: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>);
            virtual(8) fn Kdf(u: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>, za: __il::Gc<__il::Il2CppArray<u8>>, zb: __il::Gc<__il::Il2CppArray<u8>>, klen: i32) -> __il::Gc<__il::Il2CppArray<u8>>;
            ctor fn New_0();
            ctor fn New_IDigest1(digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>);
            inst fn Reduce(x: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            inst fn S1(digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>, u: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>, inner: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn S2(digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>, u: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>, inner: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_IDigest1(digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>) = ".ctor";
        }
    }
}
