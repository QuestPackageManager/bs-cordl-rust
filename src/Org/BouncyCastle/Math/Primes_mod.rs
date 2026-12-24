use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Math+Primes")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Math", "Primes", feature = "Org+BouncyCastle+Math+Primes")]
    class Primes: __il::Il2CppObject, contract = Primes_Methods {
        types {
            #[cfg(feature = "Org+BouncyCastle+Math+Primes+MROutput")]
            pub MROutput = crate::Org::BouncyCastle::Math::Primes_MROutput;
            #[cfg(feature = "Org+BouncyCastle+Math+Primes+STOutput")]
            pub STOutput = crate::Org::BouncyCastle::Math::Primes_STOutput;
        }
        methods {
            static fn CheckCandidate(n: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, name: __il::Gc<__il::Il2CppString>);
            static fn EnhancedMRProbablePrimeTest(candidate: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>, iterations: i32) -> __il::Gc<crate::Org::BouncyCastle::Math::Primes_MROutput>;
            static fn Extract32(bs: __il::Gc<__il::Il2CppArray<u8>>) -> u32;
            static fn GenerateSTRandomPrime(hash: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>, length: i32, inputSeed: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<crate::Org::BouncyCastle::Math::Primes_STOutput>;
            static fn HasAnySmallFactors(candidate: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> bool;
            static fn Hash(d: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>, input: __il::Gc<__il::Il2CppArray<u8>>, output: __il::Gc<__il::Il2CppArray<u8>>, outPos: i32);
            static fn HashGen(d: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>, seed: __il::Gc<__il::Il2CppArray<u8>>, count: i32) -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            static fn ImplHasAnySmallFactors(x: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> bool;
            static fn ImplMRProbablePrimeToBase(w: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, wSubOne: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, m: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, a: i32, b: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> bool;
            static fn ImplSTRandomPrime(d: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>, length: i32, primeSeed: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<crate::Org::BouncyCastle::Math::Primes_STOutput>;
            static fn Inc(seed: __il::Gc<__il::Il2CppArray<u8>>, c: i32);
            static fn IsMRProbablePrime(candidate: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>, iterations: i32) -> bool;
            static fn IsMRProbablePrimeToBase(candidate: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, baseValue: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> bool;
            static fn IsPrime32(x: u32) -> bool;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Org+BouncyCastle+Math+Primes+MROutput")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Math", "Primes/MROutput", feature = "Org+BouncyCastle+Math+Primes+MROutput")]
    class Primes_MROutput: __il::Il2CppObject {
        fields {
            pub mProvablyComposite: bool,
            pub mFactor: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
        }
        methods {
            ctor fn New(provablyComposite: bool, factor: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>);
            static fn ProbablyPrime() -> __il::Gc<crate::Org::BouncyCastle::Math::Primes_MROutput>;
            static fn ProvablyCompositeNotPrimePower() -> __il::Gc<crate::Org::BouncyCastle::Math::Primes_MROutput>;
            static fn ProvablyCompositeWithFactor(factor: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> __il::Gc<crate::Org::BouncyCastle::Math::Primes_MROutput>;
            inst fn _ctor(provablyComposite: bool, factor: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) = ".ctor";
            inst fn get_Factor() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            inst fn get_IsNotPrimePower() -> bool;
            inst fn get_IsProvablyComposite() -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_Org+BouncyCastle+Math+Primes+STOutput")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Math", "Primes/STOutput", feature = "Org+BouncyCastle+Math+Primes+STOutput")]
    class Primes_STOutput: __il::Il2CppObject {
        fields {
            pub mPrime: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
            pub mPrimeSeed: __il::Gc<__il::Il2CppArray<u8>>,
            pub mPrimeGenCounter: i32,
        }
        methods {
            ctor fn New(prime: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, primeSeed: __il::Gc<__il::Il2CppArray<u8>>, primeGenCounter: i32);
            inst fn _ctor(prime: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, primeSeed: __il::Gc<__il::Il2CppArray<u8>>, primeGenCounter: i32) = ".ctor";
            inst fn get_Prime() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            inst fn get_PrimeGenCounter() -> i32;
            inst fn get_PrimeSeed() -> __il::Gc<__il::Il2CppArray<u8>>;
        }
    }
}
