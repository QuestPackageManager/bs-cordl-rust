use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Signers+IsoTrailers")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Signers", "IsoTrailers", feature = "Org+BouncyCastle+Crypto+Signers+IsoTrailers")]
    class IsoTrailers: __il::Il2CppObject {
        consts {
            TRAILER_IMPLICIT: i32 = 188i32;
            TRAILER_RIPEMD128: i32 = 13004i32;
            TRAILER_RIPEMD160: i32 = 12748i32;
            TRAILER_SHA1: i32 = 13260i32;
            TRAILER_SHA224: i32 = 14540i32;
            TRAILER_SHA256: i32 = 13516i32;
            TRAILER_SHA384: i32 = 14028i32;
            TRAILER_SHA512: i32 = 13772i32;
            TRAILER_SHA512_224: i32 = 14796i32;
            TRAILER_SHA512_256: i32 = 16588i32;
            TRAILER_WHIRLPOOL: i32 = 14284i32;
        }
        methods {
            static fn CreateTrailerMap() -> __il::Gc<crate::System::Collections::IDictionary>;
            static fn GetTrailer(digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>) -> i32;
            ctor fn New();
            static fn NoTrailerAvailable(digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>) -> bool;
            inst fn _ctor() = ".ctor";
        }
    }
}
