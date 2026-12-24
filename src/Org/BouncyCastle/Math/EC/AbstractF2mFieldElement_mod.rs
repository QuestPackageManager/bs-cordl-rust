use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Math+EC+AbstractF2mFieldElement")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Math.EC", "AbstractF2mFieldElement", feature = "Org+BouncyCastle+Math+EC+AbstractF2mFieldElement")]
    class AbstractF2mFieldElement: crate::Org::BouncyCastle::Math::EC::ECFieldElement, contract = AbstractF2mFieldElement_Methods {
        methods {
            virtual(27) fn HalfTrace() -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>;
            ctor fn New();
            virtual(29) fn Trace() -> i32;
            inst fn _ctor() = ".ctor";
            virtual(28) fn get_HasFastTrace() -> bool;
        }
    }
}
