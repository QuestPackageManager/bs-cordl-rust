use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crmf+PKMacBuilder")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crmf", "PKMacBuilder", feature = "Org+BouncyCastle+Crmf+PKMacBuilder")]
    class PKMacBuilder: __il::Il2CppObject {
        fields {
            pub owf: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>,
            pub mac: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>,
            pub provider: __il::Gc<crate::Org::BouncyCastle::Crmf::IPKMacPrimitivesProvider>,
            pub random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>,
            pub parameters: __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::PbmParameter>,
            pub iterationCount: i32,
            pub saltLength: i32,
            pub maxIterations: i32,
        }
        methods {
            inst fn Build(password: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::IMacFactory>;
            inst fn CheckIterationCountCeiling(iterationCount: i32);
            inst fn GenCalculator(parameters: __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::PbmParameter>, password: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::IMacFactory>;
            ctor fn New_0();
            ctor fn New_AlgorithmIdentifier_i32_AlgorithmIdentifier_IPKMacPrimitivesProvider4(digestAlgorithmIdentifier: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>, iterationCount: i32, macAlgorithmIdentifier: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>, provider: __il::Gc<crate::Org::BouncyCastle::Crmf::IPKMacPrimitivesProvider>);
            ctor fn New_IPKMacPrimitivesProvider1(provider: __il::Gc<crate::Org::BouncyCastle::Crmf::IPKMacPrimitivesProvider>);
            ctor fn New_IPKMacPrimitivesProvider_AlgorithmIdentifier_AlgorithmIdentifier2(provider: __il::Gc<crate::Org::BouncyCastle::Crmf::IPKMacPrimitivesProvider>, digestAlgorithmIdentifier: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>, macAlgorithmIdentifier: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>);
            ctor fn New_IPKMacPrimitivesProvider_i32_3(provider: __il::Gc<crate::Org::BouncyCastle::Crmf::IPKMacPrimitivesProvider>, maxIterations: i32);
            inst fn SetIterationCount(iterationCount: i32) -> __il::Gc<crate::Org::BouncyCastle::Crmf::PKMacBuilder>;
            inst fn SetParameters(parameters: __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::PbmParameter>) -> __il::Gc<crate::Org::BouncyCastle::Crmf::PKMacBuilder>;
            inst fn SetSaltLength(saltLength: i32) -> __il::Gc<crate::Org::BouncyCastle::Crmf::PKMacBuilder>;
            inst fn SetSecureRandom(random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>) -> __il::Gc<crate::Org::BouncyCastle::Crmf::PKMacBuilder>;
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_AlgorithmIdentifier_i32_AlgorithmIdentifier_IPKMacPrimitivesProvider4(digestAlgorithmIdentifier: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>, iterationCount: i32, macAlgorithmIdentifier: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>, provider: __il::Gc<crate::Org::BouncyCastle::Crmf::IPKMacPrimitivesProvider>) = ".ctor";
            inst fn _ctor_IPKMacPrimitivesProvider1(provider: __il::Gc<crate::Org::BouncyCastle::Crmf::IPKMacPrimitivesProvider>) = ".ctor";
            inst fn _ctor_IPKMacPrimitivesProvider_AlgorithmIdentifier_AlgorithmIdentifier2(provider: __il::Gc<crate::Org::BouncyCastle::Crmf::IPKMacPrimitivesProvider>, digestAlgorithmIdentifier: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>, macAlgorithmIdentifier: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>) = ".ctor";
            inst fn _ctor_IPKMacPrimitivesProvider_i32_3(provider: __il::Gc<crate::Org::BouncyCastle::Crmf::IPKMacPrimitivesProvider>, maxIterations: i32) = ".ctor";
        }
    }
}
