use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Math+EC+Multiplier+MixedNafR2LMultiplier")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Math.EC.Multiplier", "MixedNafR2LMultiplier", feature = "Org+BouncyCastle+Math+EC+Multiplier+MixedNafR2LMultiplier")]
    class MixedNafR2LMultiplier: crate::Org::BouncyCastle::Math::EC::Multiplier::AbstractECMultiplier {
        fields {
            pub additionCoord: i32,
            pub doublingCoord: i32,
        }
        methods {
            virtual(8) fn ConfigureCurve(c: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECCurve>, coord: i32) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECCurve>;
            virtual(6) fn MultiplyPositive(p: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>, k: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>;
            ctor fn New_0();
            ctor fn New_i32_i32_1(additionCoord: i32, doublingCoord: i32);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_i32_i32_1(additionCoord: i32, doublingCoord: i32) = ".ctor";
        }
    }
}
