use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Parameters+Ed25519PublicKeyParameters")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Parameters", "Ed25519PublicKeyParameters", feature = "Org+BouncyCastle+Crypto+Parameters+Ed25519PublicKeyParameters")]
    class Ed25519PublicKeyParameters: crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter {
        fields {
            pub data: __il::Gc<__il::Il2CppArray<u8>>,
        }
        methods {
            inst fn Encode(buf: __il::Gc<__il::Il2CppArray<u8>>, off: i32);
            inst fn GetEncoded() -> __il::Gc<__il::Il2CppArray<u8>>;
            ctor fn New_Il2CppArray_i32_0(buf: __il::Gc<__il::Il2CppArray<u8>>, off: i32);
            ctor fn New_Stream1(input: __il::Gc<crate::System::IO::Stream>);
            inst fn _ctor_Il2CppArray_i32_0(buf: __il::Gc<__il::Il2CppArray<u8>>, off: i32) = ".ctor";
            inst fn _ctor_Stream1(input: __il::Gc<crate::System::IO::Stream>) = ".ctor";
        }
    }
}
