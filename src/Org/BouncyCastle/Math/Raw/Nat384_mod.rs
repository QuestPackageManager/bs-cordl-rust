use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Math+Raw+Nat384")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Math.Raw", "Nat384", feature = "Org+BouncyCastle+Math+Raw+Nat384")]
    class Nat384: __il::Il2CppObject, contract = Nat384_Methods {
        methods {
            static fn Mul(x: __il::Gc<__il::Il2CppArray<u32>>, y: __il::Gc<__il::Il2CppArray<u32>>, zz: __il::Gc<__il::Il2CppArray<u32>>);
            ctor fn New();
            static fn Square(x: __il::Gc<__il::Il2CppArray<u32>>, zz: __il::Gc<__il::Il2CppArray<u32>>);
            inst fn _ctor() = ".ctor";
        }
    }
}
