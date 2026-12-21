use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Icao+LdsSecurityObject")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Icao", "LdsSecurityObject", feature = "Org+BouncyCastle+Asn1+Icao+LdsSecurityObject")]
    class LdsSecurityObject: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub version: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>,
            pub digestAlgorithmIdentifier: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>,
            pub datagroupHash: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::Icao::DataGroupHash>>>,
            pub versionInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::Icao::LdsVersionInfo>,
        }
        consts {
            UBDataGroups: i32 = 16i32;
        }
        methods {
            inst fn CheckDatagroupHashSeqSize(_cordl_size: i32);
            inst fn GetDatagroupHash() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::Icao::DataGroupHash>>>;
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Icao::LdsSecurityObject>;
            ctor fn New_AlgorithmIdentifier_Il2CppArray1(digestAlgorithmIdentifier: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>, datagroupHash: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::Icao::DataGroupHash>>>);
            ctor fn New_AlgorithmIdentifier_Il2CppArray_LdsVersionInfo2(digestAlgorithmIdentifier: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>, datagroupHash: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::Icao::DataGroupHash>>>, versionInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::Icao::LdsVersionInfo>);
            ctor fn New_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_AlgorithmIdentifier_Il2CppArray1(digestAlgorithmIdentifier: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>, datagroupHash: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::Icao::DataGroupHash>>>) = ".ctor";
            inst fn _ctor_AlgorithmIdentifier_Il2CppArray_LdsVersionInfo2(digestAlgorithmIdentifier: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>, datagroupHash: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::Icao::DataGroupHash>>>, versionInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::Icao::LdsVersionInfo>) = ".ctor";
            inst fn _ctor_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn get_DigestAlgorithmIdentifier() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>;
            inst fn get_Version() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            inst fn get_VersionInfo() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Icao::LdsVersionInfo>;
        }
    }
}
