use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Mono+Security+Cryptography+MD4Managed")]
cordl_type! {
    #[il2cpp("Mono.Security.Cryptography", "MD4Managed", feature = "Mono+Security+Cryptography+MD4Managed")]
    class MD4Managed: crate::Mono::Security::Cryptography::MD4 {
        fields {
            pub state: __il::Gc<__il::Il2CppArray<u32>>,
            pub buffer: __il::Gc<__il::Il2CppArray<u8>>,
            pub count: __il::Gc<__il::Il2CppArray<u32>>,
            pub x: __il::Gc<__il::Il2CppArray<u32>>,
            pub digest: __il::Gc<__il::Il2CppArray<u8>>,
        }
        methods {
            inst fn Decode(output: __il::Gc<__il::Il2CppArray<u32>>, input: __il::Gc<__il::Il2CppArray<u8>>, index: i32);
            inst fn Encode(output: __il::Gc<__il::Il2CppArray<u8>>, input: __il::Gc<__il::Il2CppArray<u32>>);
            inst fn F(x: u32, y: u32, z: u32) -> u32;
            inst fn FF(a: __il::ByRefMut<u32>, b: u32, c: u32, d: u32, x: u32, s: u8);
            inst fn G(x: u32, y: u32, z: u32) -> u32;
            inst fn GG(a: __il::ByRefMut<u32>, b: u32, c: u32, d: u32, x: u32, s: u8);
            inst fn H(x: u32, y: u32, z: u32) -> u32;
            inst fn HH(a: __il::ByRefMut<u32>, b: u32, c: u32, d: u32, x: u32, s: u8);
            virtual(16) fn HashCore(array: __il::Gc<__il::Il2CppArray<u8>>, ibStart: i32, cbSize: i32);
            virtual(17) fn HashFinal() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(18) fn Initialize();
            inst fn MD4Transform(state: __il::Gc<__il::Il2CppArray<u32>>, block: __il::Gc<__il::Il2CppArray<u8>>, index: i32);
            ctor fn New();
            inst fn Padding(nLength: i32) -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn ROL(x: u32, n: u8) -> u32;
            inst fn _ctor() = ".ctor";
        }
    }
}
