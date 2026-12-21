use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Operators+GenericKey")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Operators", "GenericKey", feature = "Org+BouncyCastle+Crypto+Operators+GenericKey")]
    class GenericKey: __il::Il2CppObject {
        fields {
            pub algorithmIdentifier: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>,
            pub representation: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            ctor fn New_AlgorithmIdentifier_Il2CppArray1(algorithmIdentifier: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>, representation: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New_AlgorithmIdentifier_Il2CppObject2(algorithmIdentifier: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>, representation: __il::Gc<__il::Il2CppObject>);
            ctor fn New_Il2CppObject0(representation: __il::Gc<__il::Il2CppObject>);
            inst fn _ctor_AlgorithmIdentifier_Il2CppArray1(algorithmIdentifier: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>, representation: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn _ctor_AlgorithmIdentifier_Il2CppObject2(algorithmIdentifier: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>, representation: __il::Gc<__il::Il2CppObject>) = ".ctor";
            inst fn _ctor_Il2CppObject0(representation: __il::Gc<__il::Il2CppObject>) = ".ctor";
            inst fn get_AlgorithmIdentifier() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>;
            inst fn get_Representation() -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
