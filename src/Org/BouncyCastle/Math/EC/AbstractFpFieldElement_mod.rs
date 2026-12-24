use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Math+EC+AbstractFpFieldElement")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Math.EC", "AbstractFpFieldElement", feature = "Org+BouncyCastle+Math+EC+AbstractFpFieldElement")]
    class AbstractFpFieldElement: crate::Org::BouncyCastle::Math::EC::ECFieldElement, contract = AbstractFpFieldElement_Methods {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
