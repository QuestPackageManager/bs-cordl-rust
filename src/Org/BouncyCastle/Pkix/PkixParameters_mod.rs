use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Pkix+PkixParameters")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Pkix", "PkixParameters", feature = "Org+BouncyCastle+Pkix+PkixParameters")]
    class PkixParameters: __il::Il2CppObject {
        fields {
            pub trustAnchors: __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>,
            pub date: __il::Gc<crate::Org::BouncyCastle::Utilities::Date::DateTimeObject>,
            pub certPathCheckers: __il::Gc<crate::System::Collections::IList>,
            pub revocationEnabled: bool,
            pub initialPolicies: __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>,
            pub explicitPolicyRequired: bool,
            pub anyPolicyInhibited: bool,
            pub policyMappingInhibited: bool,
            pub policyQualifiersRejected: bool,
            pub certSelector: __il::Gc<crate::Org::BouncyCastle::X509::Store::IX509Selector>,
            pub stores: __il::Gc<crate::System::Collections::IList>,
            pub selector: __il::Gc<crate::Org::BouncyCastle::X509::Store::IX509Selector>,
            pub additionalLocationsEnabled: bool,
            pub additionalStores: __il::Gc<crate::System::Collections::IList>,
            pub trustedACIssuers: __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>,
            pub necessaryACAttributes: __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>,
            pub prohibitedACAttributes: __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>,
            pub attrCertCheckers: __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>,
            pub validityModel: i32,
            pub useDeltas: bool,
        }
        consts {
            ChainValidityModel: i32 = 1i32;
            PkixValidityModel: i32 = 0i32;
        }
        methods {
            virtual(33) fn AddAdditionalStore(store: __il::Gc<crate::Org::BouncyCastle::X509::Store::IX509Store>);
            virtual(24) fn AddCertPathChecker(checker: __il::Gc<crate::Org::BouncyCastle::Pkix::PkixCertPathChecker>);
            virtual(32) fn AddStore(store: __il::Gc<crate::Org::BouncyCastle::X509::Store::IX509Store>);
            virtual(25) fn Clone() -> __il::Gc<__il::Il2CppObject>;
            virtual(34) fn GetAdditionalStores() -> __il::Gc<crate::System::Collections::IList>;
            virtual(46) fn GetAttrCertCheckers() -> __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>;
            virtual(23) fn GetCertPathCheckers() -> __il::Gc<crate::System::Collections::IList>;
            virtual(20) fn GetInitialPolicies() -> __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>;
            virtual(42) fn GetNecessaryACAttributes() -> __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>;
            virtual(44) fn GetProhibitedACAttributes() -> __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>;
            virtual(35) fn GetStores() -> __il::Gc<crate::System::Collections::IList>;
            virtual(18) fn GetTargetCertConstraints() -> __il::Gc<crate::Org::BouncyCastle::X509::Store::X509CertStoreSelector>;
            virtual(38) fn GetTargetConstraints() -> __il::Gc<crate::Org::BouncyCastle::X509::Store::IX509Selector>;
            virtual(16) fn GetTrustAnchors() -> __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>;
            virtual(40) fn GetTrustedACIssuers() -> __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>;
            ctor fn New(trustAnchors: __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>);
            virtual(37) fn SetAdditionalLocationsEnabled(enabled: bool);
            virtual(47) fn SetAttrCertCheckers(attrCertCheckers: __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>);
            virtual(22) fn SetCertPathCheckers(checkers: __il::Gc<crate::System::Collections::IList>);
            virtual(21) fn SetInitialPolicies(initialPolicies: __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>);
            virtual(43) fn SetNecessaryACAttributes(necessaryACAttributes: __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>);
            virtual(26) fn SetParams(parameters: __il::Gc<crate::Org::BouncyCastle::Pkix::PkixParameters>);
            virtual(45) fn SetProhibitedACAttributes(prohibitedACAttributes: __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>);
            virtual(31) fn SetStores(stores: __il::Gc<crate::System::Collections::IList>);
            virtual(19) fn SetTargetCertConstraints(selector: __il::Gc<crate::Org::BouncyCastle::X509::Store::IX509Selector>);
            virtual(39) fn SetTargetConstraints(selector: __il::Gc<crate::Org::BouncyCastle::X509::Store::IX509Selector>);
            virtual(17) fn SetTrustAnchors(tas: __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>);
            virtual(41) fn SetTrustedACIssuers(trustedACIssuers: __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>);
            inst fn _ctor(trustAnchors: __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>) = ".ctor";
            virtual(14) fn get_Date() -> __il::Gc<crate::Org::BouncyCastle::Utilities::Date::DateTimeObject>;
            virtual(36) fn get_IsAdditionalLocationsEnabled() -> bool;
            virtual(8) fn get_IsAnyPolicyInhibited() -> bool;
            virtual(6) fn get_IsExplicitPolicyRequired() -> bool;
            virtual(10) fn get_IsPolicyMappingInhibited() -> bool;
            virtual(12) fn get_IsPolicyQualifiersRejected() -> bool;
            virtual(4) fn get_IsRevocationEnabled() -> bool;
            virtual(27) fn get_IsUseDeltasEnabled() -> bool;
            virtual(29) fn get_ValidityModel() -> i32;
            virtual(15) fn set_Date(value: __il::Gc<crate::Org::BouncyCastle::Utilities::Date::DateTimeObject>);
            virtual(9) fn set_IsAnyPolicyInhibited(value: bool);
            virtual(7) fn set_IsExplicitPolicyRequired(value: bool);
            virtual(11) fn set_IsPolicyMappingInhibited(value: bool);
            virtual(13) fn set_IsPolicyQualifiersRejected(value: bool);
            virtual(5) fn set_IsRevocationEnabled(value: bool);
            virtual(28) fn set_IsUseDeltasEnabled(value: bool);
            virtual(30) fn set_ValidityModel(value: i32);
        }
    }
}
