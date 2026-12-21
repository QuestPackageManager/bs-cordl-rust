use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Parameters+X25519PrivateKeyParameters")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Parameters", "X25519PrivateKeyParameters", feature = "Org+BouncyCastle+Crypto+Parameters+X25519PrivateKeyParameters")]
    class X25519PrivateKeyParameters: crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter {
        fields {
            pub data: __il::Gc<__il::Il2CppArray<u8>>,
        }
        methods {
            inst fn Encode(buf: __il::Gc<__il::Il2CppArray<u8>>, off: i32);
            inst fn GeneratePublicKey() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::X25519PublicKeyParameters>;
            inst fn GenerateSecret(publicKey: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::X25519PublicKeyParameters>, buf: __il::Gc<__il::Il2CppArray<u8>>, off: i32);
            inst fn GetEncoded() -> __il::Gc<__il::Il2CppArray<u8>>;
            ctor fn New_Il2CppArray_i32_1(buf: __il::Gc<__il::Il2CppArray<u8>>, off: i32);
            ctor fn New_SecureRandom0(random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>);
            ctor fn New_Stream2(input: __il::Gc<crate::System::IO::Stream>);
            inst fn _ctor_Il2CppArray_i32_1(buf: __il::Gc<__il::Il2CppArray<u8>>, off: i32) = ".ctor";
            inst fn _ctor_SecureRandom0(random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>) = ".ctor";
            inst fn _ctor_Stream2(input: __il::Gc<crate::System::IO::Stream>) = ".ctor";
        }
    }
}
