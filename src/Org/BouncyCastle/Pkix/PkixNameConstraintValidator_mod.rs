use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Pkix+PkixNameConstraintValidator")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Pkix", "PkixNameConstraintValidator", feature = "Org+BouncyCastle+Pkix+PkixNameConstraintValidator")]
    class PkixNameConstraintValidator: __il::Il2CppObject {
        fields {
            pub excludedSubtreesDN: __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>,
            pub excludedSubtreesDNS: __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>,
            pub excludedSubtreesEmail: __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>,
            pub excludedSubtreesURI: __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>,
            pub excludedSubtreesIP: __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>,
            pub excludedSubtreesOtherName: __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>,
            pub permittedSubtreesDN: __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>,
            pub permittedSubtreesDNS: __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>,
            pub permittedSubtreesEmail: __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>,
            pub permittedSubtreesURI: __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>,
            pub permittedSubtreesIP: __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>,
            pub permittedSubtreesOtherName: __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>,
        }
        methods {
            inst fn AddExcludedSubtree(subtree: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralSubtree>);
            inst fn CheckExcludedDN(dn: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            inst fn CheckExcludedDirectory(excluded: __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>, directory: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            inst fn CheckExcludedDns(excluded: __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>, dns: __il::Gc<__il::Il2CppString>);
            inst fn CheckExcludedEmail(excluded: __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>, email: __il::Gc<__il::Il2CppString>);
            inst fn CheckExcludedIP(excluded: __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>, ip: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn CheckExcludedOtherName(excluded: __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>, name: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::OtherName>);
            inst fn CheckExcludedUri(excluded: __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>, uri: __il::Gc<__il::Il2CppString>);
            inst fn CheckPermittedDN(dn: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            inst fn CheckPermittedDirectory(permitted: __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>, directory: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            inst fn CheckPermittedDns(permitted: __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>, dns: __il::Gc<__il::Il2CppString>);
            inst fn CheckPermittedEmail(permitted: __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>, email: __il::Gc<__il::Il2CppString>);
            inst fn CheckPermittedIP(permitted: __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>, ip: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn CheckPermittedOtherName(permitted: __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>, name: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::OtherName>);
            inst fn CheckPermittedUri(permitted: __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>, uri: __il::Gc<__il::Il2CppString>);
            inst fn CollectionsAreEqual(coll1: __il::Gc<crate::System::Collections::ICollection>, coll2: __il::Gc<crate::System::Collections::ICollection>) -> bool;
            static fn CompareTo(ip1: __il::Gc<__il::Il2CppArray<u8>>, ip2: __il::Gc<__il::Il2CppArray<u8>>) -> i32;
            virtual(0) fn Equals(o: __il::Gc<__il::Il2CppObject>) -> bool;
            static fn ExtractHostFromURL(url: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            inst fn ExtractIPsAndSubnetMasks(ipWithSubmask1: __il::Gc<__il::Il2CppArray<u8>>, ipWithSubmask2: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppArray<u8>>>>;
            inst fn ExtractNameAsString(name: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralName>) -> __il::Gc<__il::Il2CppString>;
            virtual(2) fn GetHashCode() -> i32;
            inst fn HashCode() -> i32;
            inst fn HashCollection(c: __il::Gc<crate::System::Collections::ICollection>) -> i32;
            inst fn IntersectDN(permitted: __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>, dns: __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>) -> __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>;
            inst fn IntersectDns(permitted: __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>, dnss: __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>) -> __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>;
            inst fn IntersectEmail_ISet_ISet0(permitted: __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>, emails: __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>) -> __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet> = "IntersectEmail";
            inst fn IntersectEmail_Il2CppString_Il2CppString_ISet1(email1: __il::Gc<__il::Il2CppString>, email2: __il::Gc<__il::Il2CppString>, intersect: __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>) = "IntersectEmail";
            inst fn IntersectEmptyPermittedSubtree(nameType: i32);
            inst fn IntersectIP(permitted: __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>, ips: __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>) -> __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>;
            inst fn IntersectIPRange(ipWithSubmask1: __il::Gc<__il::Il2CppArray<u8>>, ipWithSubmask2: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>;
            inst fn IntersectOtherName_ISet_ISet0(permitted: __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>, otherNames: __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>) -> __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet> = "IntersectOtherName";
            inst fn IntersectOtherName_OtherName_OtherName_ISet1(otherName1: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::OtherName>, otherName2: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::OtherName>, intersect: __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>) = "IntersectOtherName";
            inst fn IntersectPermittedSubtree(permitted: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            inst fn IntersectUri_ISet_ISet0(permitted: __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>, uris: __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>) -> __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet> = "IntersectUri";
            inst fn IntersectUri_Il2CppString_Il2CppString_ISet1(email1: __il::Gc<__il::Il2CppString>, email2: __il::Gc<__il::Il2CppString>, intersect: __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>) = "IntersectUri";
            inst fn IpWithSubnetMask(ip: __il::Gc<__il::Il2CppArray<u8>>, subnetMask: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn IsDirectoryConstrained(constraints: __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>, directory: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) -> bool;
            inst fn IsDnsConstrained_ISet1(constraints: __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>, dns: __il::Gc<__il::Il2CppString>) -> bool = "IsDnsConstrained";
            inst fn IsDnsConstrained_Il2CppString0(constraint: __il::Gc<__il::Il2CppString>, dns: __il::Gc<__il::Il2CppString>) -> bool = "IsDnsConstrained";
            inst fn IsEmailConstrained_ISet1(constraints: __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>, email: __il::Gc<__il::Il2CppString>) -> bool = "IsEmailConstrained";
            inst fn IsEmailConstrained_Il2CppString0(constraint: __il::Gc<__il::Il2CppString>, email: __il::Gc<__il::Il2CppString>) -> bool = "IsEmailConstrained";
            inst fn IsIPConstrained_ISet1(constraints: __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>, ip: __il::Gc<__il::Il2CppArray<u8>>) -> bool = "IsIPConstrained";
            inst fn IsIPConstrained_Il2CppArray0(constraint: __il::Gc<__il::Il2CppArray<u8>>, ip: __il::Gc<__il::Il2CppArray<u8>>) -> bool = "IsIPConstrained";
            inst fn IsOtherNameConstrained_ISet1(constraints: __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>, otherName: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::OtherName>) -> bool = "IsOtherNameConstrained";
            inst fn IsOtherNameConstrained_OtherName0(constraint: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::OtherName>, otherName: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::OtherName>) -> bool = "IsOtherNameConstrained";
            inst fn IsUriConstrained_ISet1(constraints: __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>, uri: __il::Gc<__il::Il2CppString>) -> bool = "IsUriConstrained";
            inst fn IsUriConstrained_Il2CppString0(constraint: __il::Gc<__il::Il2CppString>, uri: __il::Gc<__il::Il2CppString>) -> bool = "IsUriConstrained";
            static fn Max(ip1: __il::Gc<__il::Il2CppArray<u8>>, ip2: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn Min(ip1: __il::Gc<__il::Il2CppArray<u8>>, ip2: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn MinMaxIPs(ip1: __il::Gc<__il::Il2CppArray<u8>>, subnetmask1: __il::Gc<__il::Il2CppArray<u8>>, ip2: __il::Gc<__il::Il2CppArray<u8>>, subnetmask2: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppArray<u8>>>>;
            ctor fn New();
            static fn Or(ip1: __il::Gc<__il::Il2CppArray<u8>>, ip2: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn SpecialEquals(o1: __il::Gc<__il::Il2CppObject>, o2: __il::Gc<__il::Il2CppObject>) -> bool;
            inst fn StringifyIP(ip: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppString>;
            inst fn StringifyIPCollection(ips: __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>) -> __il::Gc<__il::Il2CppString>;
            inst fn StringifyOtherNameCollection(otherNames: __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>) -> __il::Gc<__il::Il2CppString>;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn UnionDN(excluded: __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>, dn: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) -> __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>;
            inst fn UnionDns(excluded: __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>, dns: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>;
            inst fn UnionEmail_ISet0(excluded: __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>, email: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet> = "UnionEmail";
            inst fn UnionEmail_Il2CppString_ISet1(email1: __il::Gc<__il::Il2CppString>, email2: __il::Gc<__il::Il2CppString>, _cordl_union: __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>) = "UnionEmail";
            inst fn UnionIP(excluded: __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>, ip: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>;
            inst fn UnionIPRange(ipWithSubmask1: __il::Gc<__il::Il2CppArray<u8>>, ipWithSubmask2: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>;
            inst fn UnionOtherName(permitted: __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>, otherName: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::OtherName>) -> __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>;
            inst fn UnionUri(excluded: __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>, uri: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>;
            static fn WithinDNSubtree(dns: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>, subtree: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) -> bool;
            inst fn WithinDomain(testDomain: __il::Gc<__il::Il2CppString>, domain: __il::Gc<__il::Il2CppString>) -> bool;
            inst fn _ctor() = ".ctor";
            inst fn checkExcluded(name: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralName>);
            inst fn checkPermitted(name: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralName>);
            inst fn unionURI(email1: __il::Gc<__il::Il2CppString>, email2: __il::Gc<__il::Il2CppString>, _cordl_union: __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>);
        }
    }
}
