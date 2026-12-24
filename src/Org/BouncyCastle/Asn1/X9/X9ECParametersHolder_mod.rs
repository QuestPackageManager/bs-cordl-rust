use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+X9+X9ECParametersHolder")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.X9", "X9ECParametersHolder", feature = "Org+BouncyCastle+Asn1+X9+X9ECParametersHolder")]
    class X9ECParametersHolder: __il::Il2CppObject, contract = X9ECParametersHolder_Methods {
        fields {
            pub parameters: __il::Gc<crate::Org::BouncyCastle::Asn1::X9::X9ECParameters>,
        }
        methods {
            abstract(4) fn CreateParameters() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X9::X9ECParameters>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_Parameters() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X9::X9ECParameters>;
        }
    }
}
