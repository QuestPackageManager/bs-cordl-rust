use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Pkix+PkixCertPathValidatorUtilities")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Pkix", "PkixCertPathValidatorUtilities", feature = "Org+BouncyCastle+Pkix+PkixCertPathValidatorUtilities")]
    class PkixCertPathValidatorUtilities: __il::Il2CppObject {
        methods {
            static fn AddAdditionalStoreFromLocation(location: __il::Gc<__il::Il2CppString>, pkixParams: __il::Gc<crate::Org::BouncyCastle::Pkix::PkixParameters>);
            static fn AddAdditionalStoresFromAltNames(cert: __il::Gc<crate::Org::BouncyCastle::X509::X509Certificate>, pkixParams: __il::Gc<crate::Org::BouncyCastle::Pkix::PkixParameters>);
            static fn AddAdditionalStoresFromCrlDistributionPoint(crldp: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::CrlDistPoint>, pkixParams: __il::Gc<crate::Org::BouncyCastle::Pkix::PkixParameters>);
            static fn FindCertificates_X509AttrCertStoreSelector1(certSelect: __il::Gc<crate::Org::BouncyCastle::X509::Store::X509AttrCertStoreSelector>, certStores: __il::Gc<crate::System::Collections::IList>) -> __il::Gc<crate::System::Collections::ICollection> = "FindCertificates";
            static fn FindCertificates_X509CertStoreSelector0(certSelect: __il::Gc<crate::Org::BouncyCastle::X509::Store::X509CertStoreSelector>, certStores: __il::Gc<crate::System::Collections::IList>) -> __il::Gc<crate::System::Collections::ICollection> = "FindCertificates";
            static fn FindIssuerCerts(cert: __il::Gc<crate::Org::BouncyCastle::X509::X509Certificate>, pkixParams: __il::Gc<crate::Org::BouncyCastle::Pkix::PkixBuilderParameters>) -> __il::Gc<crate::System::Collections::ICollection>;
            static fn FindTrustAnchor(cert: __il::Gc<crate::Org::BouncyCastle::X509::X509Certificate>, trustAnchors: __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>) -> __il::Gc<crate::Org::BouncyCastle::Pkix::TrustAnchor>;
            static fn GetAlgorithmIdentifier(key: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>;
            static fn GetCertStatus(validDate: crate::System::DateTime, crl: __il::Gc<crate::Org::BouncyCastle::X509::X509Crl>, cert: __il::Gc<__il::Il2CppObject>, certStatus: __il::Gc<crate::Org::BouncyCastle::Pkix::CertStatus>);
            static fn GetCompleteCrls(dp: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::DistributionPoint>, cert: __il::Gc<__il::Il2CppObject>, currentDate: crate::System::DateTime, paramsPKIX: __il::Gc<crate::Org::BouncyCastle::Pkix::PkixParameters>) -> __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>;
            static fn GetCrlIssuersFromDistributionPoint(dp: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::DistributionPoint>, issuerPrincipals: __il::Gc<crate::System::Collections::ICollection>, selector: __il::Gc<crate::Org::BouncyCastle::X509::Store::X509CrlStoreSelector>, pkixParams: __il::Gc<crate::Org::BouncyCastle::Pkix::PkixParameters>);
            static fn GetDeltaCrls(currentDate: crate::System::DateTime, paramsPKIX: __il::Gc<crate::Org::BouncyCastle::Pkix::PkixParameters>, completeCRL: __il::Gc<crate::Org::BouncyCastle::X509::X509Crl>) -> __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>;
            static fn GetExtensionValue(ext: __il::Gc<crate::Org::BouncyCastle::X509::IX509Extension>, oid: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            static fn GetIssuerPrincipal(cert: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Name>;
            static fn GetNextWorkingKey(certs: __il::Gc<crate::System::Collections::IList>, index: i32) -> __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>;
            static fn GetQualifierSet(qualifiers: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) -> __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>;
            static fn GetSerialNumber(cert: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            static fn GetValidCertDateFromValidityModel(paramsPkix: __il::Gc<crate::Org::BouncyCastle::Pkix::PkixParameters>, certPath: __il::Gc<crate::Org::BouncyCastle::Pkix::PkixCertPath>, index: i32) -> crate::System::DateTime;
            static fn GetValidDate(paramsPKIX: __il::Gc<crate::Org::BouncyCastle::Pkix::PkixParameters>) -> crate::System::DateTime;
            static fn IsAnyPolicy(policySet: __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>) -> bool;
            static fn IsIssuerTrustAnchor(cert: __il::Gc<crate::Org::BouncyCastle::X509::X509Certificate>, trustAnchors: __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>) -> bool;
            static fn IsSelfIssued(cert: __il::Gc<crate::Org::BouncyCastle::X509::X509Certificate>) -> bool;
            ctor fn New();
            static fn PrepareNextCertB1(i: i32, policyNodes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Collections::IList>>>, id_p: __il::Gc<__il::Il2CppString>, m_idp: __il::Gc<crate::System::Collections::IDictionary>, cert: __il::Gc<crate::Org::BouncyCastle::X509::X509Certificate>);
            static fn PrepareNextCertB2(i: i32, policyNodes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Collections::IList>>>, id_p: __il::Gc<__il::Il2CppString>, validPolicyTree: __il::Gc<crate::Org::BouncyCastle::Pkix::PkixPolicyNode>) -> __il::Gc<crate::Org::BouncyCastle::Pkix::PkixPolicyNode>;
            static fn ProcessCertD1i(index: i32, policyNodes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Collections::IList>>>, pOid: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, pq: __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>) -> bool;
            static fn ProcessCertD1ii(index: i32, policyNodes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Collections::IList>>>, _poid: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, _pq: __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>);
            static fn RemovePolicyNode(validPolicyTree: __il::Gc<crate::Org::BouncyCastle::Pkix::PkixPolicyNode>, policyNodes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Collections::IList>>>, _node: __il::Gc<crate::Org::BouncyCastle::Pkix::PkixPolicyNode>) -> __il::Gc<crate::Org::BouncyCastle::Pkix::PkixPolicyNode>;
            static fn RemovePolicyNodeRecurse(policyNodes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Collections::IList>>>, _node: __il::Gc<crate::Org::BouncyCastle::Pkix::PkixPolicyNode>);
            inst fn _ctor() = ".ctor";
            static fn isDeltaCrl(crl: __il::Gc<crate::Org::BouncyCastle::X509::X509Crl>) -> bool;
        }
    }
}
