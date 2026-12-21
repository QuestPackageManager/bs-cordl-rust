use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Math+EC+Multiplier+ValidityPreCompInfo")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Math.EC.Multiplier", "ValidityPreCompInfo", feature = "Org+BouncyCastle+Math+EC+Multiplier+ValidityPreCompInfo")]
    class ValidityPreCompInfo: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Math::EC::Multiplier::PreCompInfo,
        }
        fields {
            pub failed: bool,
            pub curveEquationPassed: bool,
            pub orderPassed: bool,
        }
        methods {
            inst fn HasCurveEquationPassed() -> bool;
            inst fn HasFailed() -> bool;
            inst fn HasOrderPassed() -> bool;
            ctor fn New();
            inst fn ReportCurveEquationPassed();
            inst fn ReportFailed();
            inst fn ReportOrderPassed();
            inst fn _ctor() = ".ctor";
        }
    }
}
