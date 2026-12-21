use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Mono+Math+Prime+PrimalityTest")]
cordl_type! {
    #[il2cpp("Mono.Math.Prime", "PrimalityTest", feature = "Mono+Math+Prime+PrimalityTest")]
    class PrimalityTest: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(bi: __il::Gc<crate::Mono::Math::BigInteger>, confidence: crate::Mono::Math::Prime::ConfidenceFactor) -> bool;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
