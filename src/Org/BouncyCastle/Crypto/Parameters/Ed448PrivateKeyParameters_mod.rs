use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Parameters+Ed448PrivateKeyParameters")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Parameters", "Ed448PrivateKeyParameters", feature = "Org+BouncyCastle+Crypto+Parameters+Ed448PrivateKeyParameters")]
    class Ed448PrivateKeyParameters: crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter {
        fields {
            pub data: __il::Gc<__il::Il2CppArray<u8>>,
            pub cachedPublicKey: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::Ed448PublicKeyParameters>,
        }
        methods {
            inst fn Encode(buf: __il::Gc<__il::Il2CppArray<u8>>, off: i32);
            inst fn GeneratePublicKey() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::Ed448PublicKeyParameters>;
            inst fn GetEncoded() -> __il::Gc<__il::Il2CppArray<u8>>;
            ctor fn New_Il2CppArray_i32_1(buf: __il::Gc<__il::Il2CppArray<u8>>, off: i32);
            ctor fn New_SecureRandom0(random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>);
            ctor fn New_Stream2(input: __il::Gc<crate::System::IO::Stream>);
            inst fn Sign_Ed448PublicKeyParameters_Il2CppArray_i32_Il2CppArray_i32_0(algorithm: crate::Org::BouncyCastle::Math::EC::Rfc8032::Ed448_Algorithm, publicKey: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::Ed448PublicKeyParameters>, ctx: __il::Gc<__il::Il2CppArray<u8>>, msg: __il::Gc<__il::Il2CppArray<u8>>, msgOff: i32, msgLen: i32, sig: __il::Gc<__il::Il2CppArray<u8>>, sigOff: i32) = "Sign";
            inst fn Sign_Il2CppArray_i32_Il2CppArray_i32_1(algorithm: crate::Org::BouncyCastle::Math::EC::Rfc8032::Ed448_Algorithm, ctx: __il::Gc<__il::Il2CppArray<u8>>, msg: __il::Gc<__il::Il2CppArray<u8>>, msgOff: i32, msgLen: i32, sig: __il::Gc<__il::Il2CppArray<u8>>, sigOff: i32) = "Sign";
            inst fn _ctor_Il2CppArray_i32_1(buf: __il::Gc<__il::Il2CppArray<u8>>, off: i32) = ".ctor";
            inst fn _ctor_SecureRandom0(random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>) = ".ctor";
            inst fn _ctor_Stream2(input: __il::Gc<crate::System::IO::Stream>) = ".ctor";
        }
    }
}
