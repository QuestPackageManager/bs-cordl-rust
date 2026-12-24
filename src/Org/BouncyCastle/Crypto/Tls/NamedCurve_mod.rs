use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+NamedCurve")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "NamedCurve", feature = "Org+BouncyCastle+Crypto+Tls+NamedCurve")]
    class NamedCurve: __il::Il2CppObject, contract = NamedCurve_Methods {
        consts {
            arbitrary_explicit_char2_curves: i32 = 65282i32;
            arbitrary_explicit_prime_curves: i32 = 65281i32;
            brainpoolP256r1: i32 = 26i32;
            brainpoolP384r1: i32 = 27i32;
            brainpoolP512r1: i32 = 28i32;
            secp160k1: i32 = 15i32;
            secp160r1: i32 = 16i32;
            secp160r2: i32 = 17i32;
            secp192k1: i32 = 18i32;
            secp192r1: i32 = 19i32;
            secp224k1: i32 = 20i32;
            secp224r1: i32 = 21i32;
            secp256k1: i32 = 22i32;
            secp256r1: i32 = 23i32;
            secp384r1: i32 = 24i32;
            secp521r1: i32 = 25i32;
            sect163k1: i32 = 1i32;
            sect163r1: i32 = 2i32;
            sect163r2: i32 = 3i32;
            sect193r1: i32 = 4i32;
            sect193r2: i32 = 5i32;
            sect233k1: i32 = 6i32;
            sect233r1: i32 = 7i32;
            sect239k1: i32 = 8i32;
            sect283k1: i32 = 9i32;
            sect283r1: i32 = 10i32;
            sect409k1: i32 = 11i32;
            sect409r1: i32 = 12i32;
            sect571k1: i32 = 13i32;
            sect571r1: i32 = 14i32;
        }
        methods {
            static fn IsValid(namedCurve: i32) -> bool;
            ctor fn New();
            static fn RefersToASpecificNamedCurve(namedCurve: i32) -> bool;
            inst fn _ctor() = ".ctor";
        }
    }
}
