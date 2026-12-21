use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Mono+Math+Prime+PrimalityTests")]
cordl_type! {
    #[il2cpp("Mono.Math.Prime", "PrimalityTests", feature = "Mono+Math+Prime+PrimalityTests")]
    class PrimalityTests: __il::Il2CppObject {
        methods {
            static fn GetSPPRounds(bi: __il::Gc<crate::Mono::Math::BigInteger>, confidence: crate::Mono::Math::Prime::ConfidenceFactor) -> i32;
            static fn RabinMillerTest(n: __il::Gc<crate::Mono::Math::BigInteger>, confidence: crate::Mono::Math::Prime::ConfidenceFactor) -> bool;
            static fn SmallPrimeSppTest(bi: __il::Gc<crate::Mono::Math::BigInteger>, confidence: crate::Mono::Math::Prime::ConfidenceFactor) -> bool;
            static fn Test(n: __il::Gc<crate::Mono::Math::BigInteger>, confidence: crate::Mono::Math::Prime::ConfidenceFactor) -> bool;
        }
    }
}
