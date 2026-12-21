use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Digests+NullDigest")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Digests", "NullDigest", feature = "Org+BouncyCastle+Crypto+Digests+NullDigest")]
    class NullDigest: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::IDigest,
        }
        fields {
            pub bOut: __il::Gc<crate::System::IO::MemoryStream>,
        }
        methods {
            inst fn BlockUpdate(inBytes: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, len: i32);
            inst fn DoFinal(outBytes: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32) -> i32;
            inst fn GetByteLength() -> i32;
            inst fn GetDigestSize() -> i32;
            ctor fn New();
            inst fn Reset();
            inst fn Update(b: u8);
            inst fn _ctor() = ".ctor";
            inst fn get_AlgorithmName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
