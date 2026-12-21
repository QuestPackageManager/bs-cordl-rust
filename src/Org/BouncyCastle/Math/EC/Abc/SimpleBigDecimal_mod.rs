use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Math+EC+Abc+SimpleBigDecimal")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Math.EC.Abc", "SimpleBigDecimal", feature = "Org+BouncyCastle+Math+EC+Abc+SimpleBigDecimal")]
    class SimpleBigDecimal: __il::Il2CppObject {
        fields {
            pub bigInt: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
            pub scale: i32,
        }
        methods {
            inst fn Add_BigInteger1(b: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::Abc::SimpleBigDecimal> = "Add";
            inst fn Add_SimpleBigDecimal0(b: __il::Gc<crate::Org::BouncyCastle::Math::EC::Abc::SimpleBigDecimal>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::Abc::SimpleBigDecimal> = "Add";
            inst fn AdjustScale(newScale: i32) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::Abc::SimpleBigDecimal>;
            inst fn CheckScale(b: __il::Gc<crate::Org::BouncyCastle::Math::EC::Abc::SimpleBigDecimal>);
            inst fn CompareTo_BigInteger1(val: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> i32 = "CompareTo";
            inst fn CompareTo_SimpleBigDecimal0(val: __il::Gc<crate::Org::BouncyCastle::Math::EC::Abc::SimpleBigDecimal>) -> i32 = "CompareTo";
            inst fn Divide_BigInteger1(b: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::Abc::SimpleBigDecimal> = "Divide";
            inst fn Divide_SimpleBigDecimal0(b: __il::Gc<crate::Org::BouncyCastle::Math::EC::Abc::SimpleBigDecimal>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::Abc::SimpleBigDecimal> = "Divide";
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            inst fn Floor() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            virtual(2) fn GetHashCode() -> i32;
            static fn GetInstance(val: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, scale: i32) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::Abc::SimpleBigDecimal>;
            inst fn Multiply_BigInteger1(b: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::Abc::SimpleBigDecimal> = "Multiply";
            inst fn Multiply_SimpleBigDecimal0(b: __il::Gc<crate::Org::BouncyCastle::Math::EC::Abc::SimpleBigDecimal>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::Abc::SimpleBigDecimal> = "Multiply";
            inst fn Negate() -> __il::Gc<crate::Org::BouncyCastle::Math::EC::Abc::SimpleBigDecimal>;
            ctor fn New_BigInteger_i32_0(bigInt: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, scale: i32);
            ctor fn New_SimpleBigDecimal1(limBigDec: __il::Gc<crate::Org::BouncyCastle::Math::EC::Abc::SimpleBigDecimal>);
            inst fn Round() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            inst fn ShiftLeft(n: i32) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::Abc::SimpleBigDecimal>;
            inst fn Subtract_BigInteger1(b: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::Abc::SimpleBigDecimal> = "Subtract";
            inst fn Subtract_SimpleBigDecimal0(b: __il::Gc<crate::Org::BouncyCastle::Math::EC::Abc::SimpleBigDecimal>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::Abc::SimpleBigDecimal> = "Subtract";
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_BigInteger_i32_0(bigInt: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, scale: i32) = ".ctor";
            inst fn _ctor_SimpleBigDecimal1(limBigDec: __il::Gc<crate::Org::BouncyCastle::Math::EC::Abc::SimpleBigDecimal>) = ".ctor";
            inst fn get_IntValue() -> i32;
            inst fn get_LongValue() -> i64;
            inst fn get_Scale() -> i32;
        }
    }
}
