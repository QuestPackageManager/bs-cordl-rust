use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Pkix+PkixPolicyNode")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Pkix", "PkixPolicyNode", feature = "Org+BouncyCastle+Pkix+PkixPolicyNode")]
    class PkixPolicyNode: __il::Il2CppObject {
        fields {
            pub mChildren: __il::Gc<crate::System::Collections::IList>,
            pub mDepth: i32,
            pub mExpectedPolicies: __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>,
            pub mParent: __il::Gc<crate::Org::BouncyCastle::Pkix::PkixPolicyNode>,
            pub mPolicyQualifiers: __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>,
            pub mValidPolicy: __il::Gc<__il::Il2CppString>,
            pub mCritical: bool,
        }
        methods {
            virtual(15) fn AddChild(child: __il::Gc<crate::Org::BouncyCastle::Pkix::PkixPolicyNode>);
            virtual(18) fn Clone() -> __il::Gc<__il::Il2CppObject>;
            virtual(19) fn Copy() -> __il::Gc<crate::Org::BouncyCastle::Pkix::PkixPolicyNode>;
            ctor fn New(children: __il::Gc<crate::System::Collections::IList>, depth: i32, expectedPolicies: __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>, parent: __il::Gc<crate::Org::BouncyCastle::Pkix::PkixPolicyNode>, policyQualifiers: __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>, validPolicy: __il::Gc<__il::Il2CppString>, critical: bool);
            virtual(16) fn RemoveChild(child: __il::Gc<crate::Org::BouncyCastle::Pkix::PkixPolicyNode>);
            virtual(3) fn ToString_0() -> __il::Gc<__il::Il2CppString> = "ToString";
            virtual(17) fn ToString_Il2CppString1(indent: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn _ctor(children: __il::Gc<crate::System::Collections::IList>, depth: i32, expectedPolicies: __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>, parent: __il::Gc<crate::Org::BouncyCastle::Pkix::PkixPolicyNode>, policyQualifiers: __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>, validPolicy: __il::Gc<__il::Il2CppString>, critical: bool) = ".ctor";
            virtual(5) fn get_Children() -> __il::Gc<crate::System::Collections::IEnumerable>;
            virtual(4) fn get_Depth() -> i32;
            virtual(11) fn get_ExpectedPolicies() -> __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>;
            virtual(10) fn get_HasChildren() -> bool;
            virtual(6) fn get_IsCritical() -> bool;
            virtual(13) fn get_Parent() -> __il::Gc<crate::Org::BouncyCastle::Pkix::PkixPolicyNode>;
            virtual(8) fn get_PolicyQualifiers() -> __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>;
            virtual(9) fn get_ValidPolicy() -> __il::Gc<__il::Il2CppString>;
            virtual(12) fn set_ExpectedPolicies(value: __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>);
            virtual(7) fn set_IsCritical(value: bool);
            virtual(14) fn set_Parent(value: __il::Gc<crate::Org::BouncyCastle::Pkix::PkixPolicyNode>);
        }
    }
}
