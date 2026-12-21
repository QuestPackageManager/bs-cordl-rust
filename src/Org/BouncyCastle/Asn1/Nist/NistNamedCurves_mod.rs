use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Nist+NistNamedCurves")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Nist", "NistNamedCurves", feature = "Org+BouncyCastle+Asn1+Nist+NistNamedCurves")]
    class NistNamedCurves: __il::Il2CppObject {
        methods {
            static fn DefineCurveAlias(name: __il::Gc<__il::Il2CppString>, oid: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>);
            static fn GetByName(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X9::X9ECParameters>;
            static fn GetByOid(oid: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X9::X9ECParameters>;
            static fn GetName(oid: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>) -> __il::Gc<__il::Il2CppString>;
            static fn GetOid(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            static fn get_Names() -> __il::Gc<crate::System::Collections::IEnumerable>;
        }
    }
}
