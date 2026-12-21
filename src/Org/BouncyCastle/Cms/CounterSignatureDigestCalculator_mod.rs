use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Cms+CounterSignatureDigestCalculator")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Cms", "CounterSignatureDigestCalculator", feature = "Org+BouncyCastle+Cms+CounterSignatureDigestCalculator")]
    class CounterSignatureDigestCalculator: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Cms::IDigestCalculator,
        }
        fields {
            pub alg: __il::Gc<__il::Il2CppString>,
            pub data: __il::Gc<__il::Il2CppArray<u8>>,
        }
        methods {
            inst fn GetDigest() -> __il::Gc<__il::Il2CppArray<u8>>;
            ctor fn New(alg: __il::Gc<__il::Il2CppString>, data: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn _ctor(alg: __il::Gc<__il::Il2CppString>, data: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
        }
    }
}
