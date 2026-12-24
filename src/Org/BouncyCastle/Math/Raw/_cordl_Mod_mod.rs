use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Math+Raw+Mod")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Math.Raw", "Mod", feature = "Org+BouncyCastle+Math+Raw+Mod")]
    class _cordl_Mod: __il::Il2CppObject, contract = _cordl_Mod_Methods {
        methods {
            static fn Add(p: __il::Gc<__il::Il2CppArray<u32>>, x: __il::Gc<__il::Il2CppArray<u32>>, y: __il::Gc<__il::Il2CppArray<u32>>, z: __il::Gc<__il::Il2CppArray<u32>>);
            static fn InversionResult(p: __il::Gc<__il::Il2CppArray<u32>>, ac: i32, a: __il::Gc<__il::Il2CppArray<u32>>, z: __il::Gc<__il::Il2CppArray<u32>>);
            static fn InversionStep(p: __il::Gc<__il::Il2CppArray<u32>>, u: __il::Gc<__il::Il2CppArray<u32>>, uLen: i32, x: __il::Gc<__il::Il2CppArray<u32>>, xc: __il::ByRefMut<i32>);
            static fn Invert(p: __il::Gc<__il::Il2CppArray<u32>>, x: __il::Gc<__il::Il2CppArray<u32>>, z: __il::Gc<__il::Il2CppArray<u32>>);
            ctor fn New();
            static fn Random(p: __il::Gc<__il::Il2CppArray<u32>>) -> __il::Gc<__il::Il2CppArray<u32>>;
            static fn Subtract(p: __il::Gc<__il::Il2CppArray<u32>>, x: __il::Gc<__il::Il2CppArray<u32>>, y: __il::Gc<__il::Il2CppArray<u32>>, z: __il::Gc<__il::Il2CppArray<u32>>);
            inst fn _ctor() = ".ctor";
        }
    }
}
